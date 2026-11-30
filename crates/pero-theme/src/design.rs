//! GPUI controls for the TypeSpec design contract. Geometry and default colors
//! come from `design_tokens`; accent overrides still flow through the resolved palette.
use crate::design_tokens::{
    ACTION_BUTTON_HEIGHT, ACTION_BUTTON_PADDING, GHOST_ICON_BUTTON, ICON_GAP, LEAD_BOX,
    LIBRARY_HEADER, LIST_DARK, LIST_LIGHT, PROSE_H1_GAP, PROSE_H1_LINE, PROSE_H1_SCALE,
    PROSE_H2_GAP, PROSE_H2_LINE, PROSE_H2_SCALE, PROSE_H3_GAP, PROSE_H3_LINE, PROSE_H3_SCALE,
    PROSE_H4_GAP, PROSE_H4_LINE, PROSE_H4_SCALE, PROSE_H5_GAP, PROSE_H5_LINE, PROSE_H5_SCALE,
    PROSE_H6_GAP, PROSE_H6_LINE, PROSE_H6_SCALE, PROSE_PARAGRAPH_GAP, RADIUS_BADGE, RADIUS_BUTTON,
    RADIUS_SELECTION, RADIUS_PANEL,
    READER_MAX_WIDTH, ROW_NAV, ROW_SUB, SEARCH_FIELD_HEIGHT, SPACE_12, SPACE_16, SPACE_24, SPACE_4,
    SPACE_8, SUB_INDENT, TYPE_BODY, TYPE_CAPTION, TYPE_EYEBROW, TYPE_HEADING, TYPE_LABEL, TYPE_TITLE, WEIGHT_BODY,
    WEIGHT_HEADING, WEIGHT_LIST_TITLE, WEIGHT_TITLE,
};
use crate::{Palette, TextRole};
use gpui_kit::{
    component::{ActiveTheme, Selectable, Sizable, button::*, dialog::Dialog, input::Input},
    prelude::*,
    *,
};

#[derive(Clone, Copy)]
pub struct Chrome<'a> {
    pub palette: &'a Palette,
    pub dark: bool,
    pub ui: f32,
}

impl<'a> Chrome<'a> {
    pub fn from_app(cx: &'a App) -> Self {
        let appearance = crate::UiAppearance::global(cx);
        Self {
            palette: &appearance.palette,
            dark: appearance.dark,
            ui: appearance.typography.ui,
        }
    }

    /// Quiet persistent navigation selection, distinct from hover and focus.
    pub fn navigation_selected(self) -> Hsla {
        self.palette.text.opacity(crate::NAVIGATION_SELECTED_OPACITY)
    }

    /// Contract geometry stays at the spec pixel. Type scales with the UI size.
    pub fn geo(self, base: f32) -> Pixels {
        px(base)
    }

    pub fn text(self, base: f32) -> Pixels {
        px(if base == TYPE_TITLE {
            TextRole::Title.pixels(self.ui)
        } else if base == TYPE_HEADING {
            TextRole::Heading.pixels(self.ui)
        } else if base == TYPE_EYEBROW {
            base * self.ui / TYPE_BODY
        } else {
            (base * self.ui / TYPE_BODY).max(TYPE_CAPTION)
        })
    }

    /// Controls grow with the text while spacing and radii remain stable.
    pub fn control(self, minimum: f32) -> Pixels {
        px(minimum.max((self.ui * 1.4).ceil() + 4.))
    }

    pub fn list(self) -> Hsla {
        paint(if self.dark { LIST_DARK } else { LIST_LIGHT })
    }
}

fn paint(hex: &str) -> Hsla {
    let value = u32::from_str_radix(hex.trim_start_matches('#'), 16).expect("design hex");
    rgb(value).into()
}

fn weight(name: &str) -> FontWeight {
    if name == WEIGHT_TITLE || name == WEIGHT_HEADING {
        FontWeight::SEMIBOLD
    } else if name == WEIGHT_LIST_TITLE {
        FontWeight::MEDIUM
    } else {
        FontWeight::NORMAL
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RowLevel {
    Nav,
    Sub,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    Primary,
    Ghost,
    Danger,
}

fn wash(chrome: Chrome) -> Hsla {
    chrome.palette.surface_hover
}

fn clear(chrome: Chrome) -> Hsla {
    chrome.palette.text.opacity(0.)
}

/// Full-width row. Selection is the row fill, not a pill around the label.
pub fn interaction_row(
    id: impl Into<ElementId>,
    active: bool,
    height: f32,
    chrome: Chrome,
) -> Stateful<Div> {
    let text = chrome.palette.text;
    let selected = chrome.palette.accent_soft;
    let hover = wash(chrome);
    div()
        .id(id)
        .w_full()
        .h(chrome.control(height))
        .flex_shrink_0()
        .flex()
        .items_center()
        .rounded(chrome.geo(RADIUS_SELECTION))
        .text_size(chrome.text(TYPE_BODY))
        .text_color(text)
        .when(active, |row| row.bg(selected))
        .when(!active, move |row| row.hover(move |row| row.bg(hover)))
}

pub fn sidebar_row(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    caption: Option<SharedString>,
    count: Option<SharedString>,
    active: bool,
    level: RowLevel,
    lead: Option<AnyElement>,
    chrome: Chrome,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    let sub = level == RowLevel::Sub;
    let muted = chrome.palette.text_muted;
    let label = label.into();
    Button::new(id)
    .custom(ghost_colors(chrome, cx, chrome.navigation_selected()))
    .selected(active)
    .accessibility_label(label.clone())
    .small().w_full().h(chrome.control(if sub { ROW_SUB } else { ROW_NAV }))
    .rounded(chrome.geo(RADIUS_SELECTION))
    .border_1().border_color(clear(chrome))
    .cursor_pointer()
    .pl(chrome.geo(if sub { SPACE_8 + SUB_INDENT } else { SPACE_8 }))
    .pr(chrome.geo(SPACE_8))
    .gap(chrome.geo(ICON_GAP))
    .text_size(chrome.text(if sub { TYPE_CAPTION } else { TYPE_BODY }))
    .font_weight(weight(WEIGHT_BODY))
    .on_click(on_click)
        .child(
            div()
                .w(chrome.geo(LEAD_BOX))
                .h(chrome.geo(LEAD_BOX))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .children(lead),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_ellipsis()
                .child(label),
        )
        .children(caption.map(|caption| {
            div()
                .flex_shrink_0()
                .text_size(chrome.text(TYPE_CAPTION))
                .text_color(muted)
                .child(caption)
        }))
        .children(count.map(|count| div().flex_shrink_0()
            .text_size(chrome.text(TYPE_CAPTION)).text_color(muted).child(count)))
}

pub fn library_header(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    actions: Option<AnyElement>,
    chrome: Chrome,
) -> Stateful<Div> {
    let muted = chrome.palette.text_muted;
    div()
        .id(id)
        .w_full()
        .min_h(chrome.geo(LIBRARY_HEADER))
        .py(chrome.geo(SPACE_12))
        .flex_shrink_0()
        .px(chrome.geo(SPACE_16))
        .flex()
        .items_center()
        .justify_between()
        .gap(chrome.geo(SPACE_12))
        .bg(chrome.palette.bg)
        .text_color(chrome.palette.text)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_ellipsis()
                        .text_size(chrome.text(TYPE_TITLE))
                        .font_weight(weight(WEIGHT_TITLE))
                        .child(title.into()),
                )
                .children(subtitle.filter(|text| !text.is_empty()).map(|subtitle| {
                    div()
                        .text_ellipsis()
                        .text_size(chrome.text(TYPE_LABEL))
                        .text_color(muted)
                        .child(subtitle)
                })),
        )
        .children(actions.map(|actions| {
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(chrome.geo(ICON_GAP))
                .child(actions)
        }))
}

/// Quiet shared surface for a collection of rows or a short confirmation.
pub fn list_surface(chrome: Chrome) -> Div {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .rounded(chrome.geo(RADIUS_PANEL))
        .border(px(0.5))
        .border_color(directory_border(chrome))
        .bg(chrome.palette.surface)
        .overflow_hidden()
}

/// A scrollable detail pane with the same insets and section spacing at each entry point.
pub fn inspector_page(id: impl Into<ElementId>, chrome: Chrome) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_y_scroll()
        .p(chrome.geo(SPACE_16))
        .gap(chrome.geo(SPACE_16))
}

/// A section title and its actions. Actions wrap together when the pane is narrow.
pub fn section_header(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    actions: impl IntoIterator<Item = AnyElement>,
    chrome: Chrome,
) -> Stateful<Div> {
    let title = title.into();
    div()
        .id(id)
        .min_w_0()
        .flex()
        .items_center()
        .flex_wrap()
        .gap(chrome.geo(SPACE_8))
        .child(
            div()
                .id("heading")
                .role(Role::Heading)
                .aria_level(2)
                .aria_label(title.clone())
                .flex_1()
                .min_w_0()
                .whitespace_normal()
                .text_size(chrome.text(TYPE_BODY))
                .font_weight(weight(WEIGHT_HEADING))
                .child(title),
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(chrome.geo(SPACE_4))
                .children(actions),
        )
}

/// A compact empty state or status inside a section that already has a heading.
pub fn section_message(text: impl Into<SharedString>, kind: SettingMessage, chrome: Chrome) -> Div {
    settings_panel(
        settings_message(text, kind, chrome)
            .py(chrome.geo(SPACE_12))
            .into_any_element(),
        chrome,
    )
}

pub fn list_row(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    caption: Option<SharedString>,
    count: Option<SharedString>,
    active: bool,
    actions: Option<AnyElement>,
    chrome: Chrome,
) -> Stateful<Div> {
    let text = chrome.palette.text;
    let selected = chrome.navigation_selected();
    let hover = wash(chrome);
    div()
        .id(id)
        .w_full()
        .min_w_0()
        .rounded(chrome.geo(RADIUS_SELECTION))
        .min_h(chrome.geo(ROW_NAV))
        .h(chrome.geo(ROW_NAV))
        .px(chrome.geo(SPACE_12))
        .flex()
        .items_center()
        .gap(chrome.geo(SPACE_8))
        .text_color(text)
        .when(active, |row| row.bg(selected))
        .when(!active, move |row| row.hover(move |row| row.bg(hover)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_ellipsis()
                .text_size(chrome.text(TYPE_BODY))
                .font_weight(weight(WEIGHT_LIST_TITLE))
                .text_color(text)
                .child(title.into()),
        )
        .children(caption.filter(|text| !text.is_empty()).map(|caption| trailing_value(caption, chrome)))
        .children(count.map(|count| badge(count, chrome)))
        .children(actions)
}

pub fn reader_frame(
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    body: AnyElement,
    chrome: Chrome,
) -> Div {
    let muted = chrome.palette.text_muted;
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .min_h_0()
        .flex_1()
        .child(
            div()
                .flex_shrink_0()
                .min_h(chrome.control(ROW_NAV))
                .py(chrome.geo(SPACE_4))
                .px(chrome.geo(SPACE_16))
                .flex()
                .items_center()
                .gap(chrome.geo(SPACE_8))
                .bg(chrome.palette.bg)
                .border_b_1()
                .border_color(chrome.palette.border)
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .text_size(chrome.text(TYPE_HEADING))
                        .font_weight(weight(WEIGHT_HEADING))
                        .text_color(chrome.palette.text)
                        .child(title.into()),
                )
                .children(subtitle.filter(|text| !text.is_empty()).map(|subtitle| {
                    div()
                        .text_size(chrome.text(TYPE_CAPTION))
                        .text_color(muted)
                        .child(subtitle)
                })),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .bg(chrome.palette.surface)
                .text_color(chrome.palette.text)
                .child(
                    div().w_full().flex().justify_center().child(
                        div()
                            .w_full()
                            .max_w(chrome.geo(READER_MAX_WIDTH))
                            .px(chrome.geo(SPACE_24))
                            .py(chrome.geo(SPACE_16))
                            .child(body),
                    ),
                ),
        )
}

pub fn badge(label: impl Into<SharedString>, chrome: Chrome) -> Div {
    div()
        .flex_shrink_0()
        .px(chrome.geo(ICON_GAP))
        .rounded(chrome.geo(RADIUS_BADGE))
        .text_size(chrome.text(TYPE_LABEL))
        .font_weight(weight(WEIGHT_LIST_TITLE))
        .bg(chrome.palette.text.opacity(0.08))
        .text_color(chrome.palette.text_muted)
        .child(label.into())
}

pub fn outline_badge(label: impl Into<SharedString>, chrome: Chrome) -> Div {
    div()
        .flex_shrink_0()
        .px(chrome.geo(ICON_GAP))
        .rounded(chrome.geo(RADIUS_BADGE))
        .text_size(chrome.text(TYPE_LABEL))
        .font_weight(weight(WEIGHT_LIST_TITLE))
        .border_1()
        .border_color(chrome.palette.border)
        .text_color(chrome.palette.text_muted)
        .child(label.into())
}

pub fn empty_state(
    heading: impl Into<SharedString>,
    caption: Option<SharedString>,
    chrome: Chrome,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(chrome.geo(SPACE_8))
        .px(chrome.geo(SPACE_24))
        .py(chrome.geo(SPACE_24))
        .text_color(chrome.palette.text)
        .child(
            div()
                .text_size(chrome.text(TYPE_HEADING))
                .font_weight(weight(WEIGHT_HEADING))
                .child(heading.into()),
        )
        .children(caption.filter(|text| !text.is_empty()).map(|caption| {
            div()
                .text_size(chrome.text(TYPE_CAPTION))
                .text_color(chrome.palette.text_muted)
                .whitespace_normal()
                .child(caption)
        }))
}

/// Help under a control. JetBrains inline help: do not repeat the setting name.
fn setting_help(label: &str, text: Option<SharedString>) -> Option<SharedString> {
    text.filter(|text| {
        let text = text.as_ref().trim();
        !text.is_empty() && text != label.trim()
    })
}

/// A path, URL, count, or id on the same row as its name.
fn trailing_value(text: SharedString, chrome: Chrome) -> Div {
    div()
        .min_w_0()
        .max_w(relative(0.56))
        .text_ellipsis()
        .text_size(chrome.text(TYPE_CAPTION))
        .text_color(chrome.palette.text_muted)
        .child(text)
}

/// `group(title)`. Related rows stack under the title. The page background is
/// the surface; a group does not draw a card or a rule.
pub fn settings_group(
    label: Option<SharedString>,
    rows: impl IntoIterator<Item = AnyElement>,
    chrome: Chrome,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(chrome.geo(SPACE_4))
        .children(label.filter(|text| !text.is_empty()).map(|label| {
            let id = SharedString::from(format!("settings-group-{label}"));
            div()
                .id(id)
                .role(Role::Heading)
                .aria_level(2)
                .px(chrome.geo(SPACE_16))
                .pt(chrome.geo(SPACE_8))
                .child(eyebrow(label, chrome))
        }))
        .children(rows)
}

/// `row(label) { control }.rowComment(comment)`.
pub fn settings_row(
    label: impl Into<SharedString>,
    caption: Option<SharedString>,
    accessory: Option<AnyElement>,
    actions: AnyElement,
    chrome: Chrome,
) -> Div {
    let label = label.into();
    let caption = setting_help(&label, caption);
    div()
        .min_h(chrome.geo(ROW_NAV))
        .h(chrome.geo(ROW_NAV))
        .px(chrome.geo(SPACE_16))
        .flex()
        .items_center()
        .gap(chrome.geo(ICON_GAP))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(chrome.geo(SPACE_8))
                .text_size(chrome.text(TYPE_BODY))
                .font_weight(weight(WEIGHT_BODY))
                .text_color(chrome.palette.text)
                .child(div().min_w_0().text_ellipsis().child(label))
                .children(accessory),
        )
        .children(caption.map(|caption| trailing_value(caption, chrome)))
        .child(div().flex_shrink_0().child(actions))
}

/// `checkBox(label).comment(help)`.
pub fn settings_check(
    label: impl Into<SharedString>,
    comment: Option<SharedString>,
    control: AnyElement,
    chrome: Chrome,
) -> Div {
    let label = label.into();
    let comment = setting_help(&label, comment);
    div()
        .min_h(chrome.geo(ROW_NAV))
        .h(chrome.geo(ROW_NAV))
        .px(chrome.geo(SPACE_16))
        .flex()
        .items_center()
        .gap(chrome.geo(SPACE_12))
        .child(div().flex_1().min_w_0().child(control))
        .children(comment.map(|comment| trailing_value(comment, chrome)))
}

/// `textField().label(text, TOP)` for a field that fills the row.
pub fn settings_field(
    label: impl Into<SharedString>,
    _comment: Option<SharedString>,
    control: AnyElement,
    chrome: Chrome,
) -> Div {
    let label = label.into();
    div()
        .min_w_0()
        .px(chrome.geo(SPACE_16))
        .py(chrome.geo(SPACE_8))
        .flex()
        .flex_col()
        .gap(chrome.geo(SPACE_4))
        .child(
            div()
                .text_size(chrome.text(TYPE_BODY))
                .text_color(chrome.palette.text)
                .child(label),
        )
        .child(control)
}

/// Label and a trailing value. A value that repeats the label is omitted.
pub fn settings_status(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    chrome: Chrome,
) -> Div {
    let label = label.into();
    let value = setting_help(&label, Some(value.into()));
    div()
        .min_h(chrome.geo(ROW_NAV))
        .h(chrome.geo(ROW_NAV))
        .px(chrome.geo(SPACE_16))
        .flex()
        .items_center()
        .justify_between()
        .gap(chrome.geo(SPACE_12))
        .child(
            div()
                .min_w_0()
                .text_size(chrome.text(TYPE_BODY))
                .text_color(chrome.palette.text)
                .child(label),
        )
        .children(value.map(|value| {
            div()
                .min_w_0()
                .max_w(relative(0.56))
                .text_right()
                .text_ellipsis()
                .text_size(chrome.text(TYPE_CAPTION))
                .text_color(chrome.palette.text_muted)
                .child(value)
        }))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingMessage {
    Help,
    Status,
    Success,
    Error,
}

/// `comment()` for help that belongs to the group or the row above it.
pub fn settings_message(
    text: impl Into<SharedString>,
    kind: SettingMessage,
    chrome: Chrome,
) -> Div {
    let (color, size) = match kind {
        SettingMessage::Help => (chrome.palette.text_muted, TYPE_CAPTION),
        SettingMessage::Status => (chrome.palette.text, TYPE_BODY),
        SettingMessage::Success => (chrome.palette.success, TYPE_BODY),
        SettingMessage::Error => (chrome.palette.error, TYPE_BODY),
    };
    div()
        .px(chrome.geo(SPACE_16))
        .pb(chrome.geo(SPACE_8))
        .text_size(chrome.text(size))
        .text_color(color)
        .whitespace_normal()
        .child(text.into())
}

/// Button row. Related actions share one row and do not draw a rule.
pub fn settings_actions(actions: impl IntoIterator<Item = AnyElement>, chrome: Chrome) -> Div {
    div()
        .px(chrome.geo(SPACE_16))
        .py(chrome.geo(SPACE_8))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(chrome.geo(SPACE_8))
        .children(actions)
}

/// Local/cloud and cloud filters share one muted track. The track radius is 10
/// and the segment radius is 7; the scale's nearest steps are 12/8 and 8/6.
pub fn segmented_track(chrome: Chrome) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .p(px(3.))
        .rounded(px(10.))
        .bg(chrome.palette.surface_muted)
}

pub fn segmented_option(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    chrome: Chrome,
    cx: &App,
) -> Button {
    let fill = if selected { chrome.palette.surface } else { chrome.palette.text.opacity(0.) };
    let foreground = if selected { chrome.palette.text } else { chrome.palette.text_muted };
    Button::new(id)
        .custom(
            ButtonCustomVariant::new(cx)
                .color(fill)
                .foreground(foreground)
                .hover(if selected { chrome.palette.surface } else { wash(chrome) })
                .active(chrome.palette.surface),
        )
        .selected(selected)
        .toggled(selected)
        .small()
        .h(chrome.geo(ROW_SUB))
        .px(px(10.))
        .rounded(px(7.))
        .border_0()
        .label(label)
}

/// One outline per related settings section.
pub fn settings_panel(child: AnyElement, chrome: Chrome) -> Div {
    list_surface(chrome).child(child)
}

/// A directory of settings rows shares one boundary and one divider rhythm.
pub fn settings_rows(rows: impl IntoIterator<Item = AnyElement>, chrome: Chrome) -> Div {
    list_surface(chrome).children(rows.into_iter().enumerate().map(|(index, row)| {
        div().when(index > 0, |row| row.border_t(px(0.5)).border_color(directory_border(chrome)))
            .child(row)
    }))
}

/// Directory outline. Light uses the border role at lower emphasis. Dark uses
/// text at low opacity so the hairline is lighter than `border` `#34485D`.
pub fn directory_border(chrome: Chrome) -> Hsla {
    if chrome.dark {
        chrome.palette.text.opacity(0.28)
    } else {
        chrome.palette.border.opacity(0.55)
    }
}

/// Group label above a directory. GPUI text has no letter-spacing, so the
/// eyebrow is size, medium weight, and muted color.
pub fn eyebrow(label: impl Into<SharedString>, chrome: Chrome) -> Div {
    div()
        .text_size(chrome.text(TYPE_EYEBROW))
        .font_weight(weight(WEIGHT_LIST_TITLE))
        .text_color(chrome.palette.text_muted)
        .child(label.into())
}

pub fn settings_input(input: Input, chrome: Chrome, cx: &App) -> Input {
    crate::WorkbenchStyle::input(input, cx)
        .rounded(chrome.geo(RADIUS_BUTTON))
        .bg(chrome.palette.surface)
        .border_color(chrome.palette.border)
}

pub fn settings_dialog_frame(dialog: Dialog, chrome: Chrome) -> Dialog {
    dialog
        .rounded(chrome.geo(RADIUS_PANEL))
        .bg(chrome.palette.surface)
        .border_1()
        .border_color(chrome.palette.border)
        .overlay_closable(false)
}

pub fn settings_dialog_actions(actions: impl IntoIterator<Item = AnyElement>, chrome: Chrome) -> Div {
    div().flex().flex_wrap().justify_end().items_center()
        .gap(chrome.geo(SPACE_8)).children(actions)
}

fn ghost_colors(chrome: Chrome, cx: &App, active: Hsla) -> ButtonCustomVariant {
    ButtonCustomVariant::new(cx)
        .foreground(chrome.palette.text)
        .hover(wash(chrome))
        .active(active)
}

/// Switches the view inside a pane while the object's tab stays open.
pub fn pane_view_tab(
    id: impl Into<ElementId>, label: impl Into<SharedString>, selected: bool,
    chrome: Chrome, window: &Window, cx: &App,
) -> (Button, Pixels) {
    let label = label.into();
    let family = cx.theme().font_family.clone();
    let font_size = chrome.text(crate::TYPE_TAB);
    let padding = chrome.geo(SPACE_8);
    let run = TextRun { len: label.len(), font: font(family.clone()), ..Default::default() };
    let width = window.text_system().shape_line(label.clone(), font_size, &[run], None)
        .width().ceil() + padding * 2.;
    let button = Button::new(id)
        .custom(ghost_colors(chrome, cx, chrome.navigation_selected()))
        .role(Role::Tab)
        .selected(selected)
        .toggled(selected)
        .small()
        .w(width)
        .h(chrome.control(crate::CONTENT_TAB))
        .px(padding)
        .rounded(chrome.geo(RADIUS_SELECTION))
        .accessibility_label(label.clone())
        .child(div().flex_shrink_0().whitespace_nowrap().font_family(family).text_size(font_size).child(label));
    (button, width)
}

/// Primary, ghost, and danger share one height, padding, and radius.
/// Focus tints the border; the theme draws no ring outside the control.
pub fn action_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: ActionKind,
    chrome: Chrome,
    cx: &App,
) -> Button {
    let button = match kind {
        ActionKind::Primary => Button::new(id).primary().border_color(chrome.palette.action),
        ActionKind::Ghost => Button::new(id)
            .custom(ghost_colors(chrome, cx, chrome.palette.surface_pressed))
            .border_color(clear(chrome)),
        ActionKind::Danger => Button::new(id).danger().border_color(chrome.palette.error),
    };
    button
        .small()
        .h(chrome.control(ACTION_BUTTON_HEIGHT))
        .px(chrome.geo(ACTION_BUTTON_PADDING))
        .rounded(chrome.geo(RADIUS_BUTTON))
        .border_1()
        .text_size(chrome.text(TYPE_BODY))
        .label(label)
}

pub fn ghost_icon_button(id: impl Into<ElementId>, chrome: Chrome, cx: &App) -> Button {
    Button::new(id)
        .custom(ghost_colors(chrome, cx, chrome.palette.surface_pressed))
        .small()
        .w(chrome.control(GHOST_ICON_BUTTON))
        .h(chrome.control(GHOST_ICON_BUTTON))
        .rounded(chrome.geo(RADIUS_BUTTON))
        .border_1()
        .border_color(clear(chrome))
        .p_0()
}

/// Full-width hover shell. Matches `sidebar_row`: pointer cursor and the same wash.
/// The settings trigger is a dropdown button, whose own hover fill does not track the row.
pub fn sidebar_hover_row(
    id: impl Into<ElementId>,
    chrome: Chrome,
    child: impl IntoElement,
) -> Stateful<Div> {
    let hover = wash(chrome);
    div()
        .id(id)
        .w_full()
        .flex()
        .flex_col()
        .rounded(chrome.geo(RADIUS_SELECTION))
        .cursor_pointer()
        .hover(move |row| row.bg(hover))
        .child(child)
}

/// Sidebar action that must stay a button, with the same left icon column as `sidebar_row`.
/// Hover is painted by `sidebar_hover_row`. This fill stays clear so the two washes do not stack.
pub fn sidebar_menu_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    caption: Option<SharedString>,
    icon: impl IntoElement,
    selected: bool,
    chrome: Chrome,
    cx: &App,
) -> Button {
    let label = label.into();
    let has_caption = caption.is_some();
    Button::new(id)
        .custom(
            ButtonCustomVariant::new(cx)
                .foreground(chrome.palette.text)
                .hover(clear(chrome))
                .active(chrome.palette.accent_soft),
        )
        .selected(selected)
        .cursor_pointer()
        .small()
        .w_full()
        .h(chrome.control(ROW_NAV))
        .px(chrome.geo(SPACE_8))
        .rounded(chrome.geo(RADIUS_SELECTION))
        .justify_start()
        .border_1()
        .border_color(clear(chrome))
        .text_size(chrome.text(TYPE_BODY))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(chrome.geo(ICON_GAP))
                .font_weight(weight(WEIGHT_BODY))
                .child(
                    div()
                        .w(chrome.geo(LEAD_BOX))
                        .h(chrome.geo(LEAD_BOX))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon),
                )
                .child(
                    div()
                        .min_w_0()
                        .when(!has_caption, |text| text.flex_1())
                        .text_ellipsis()
                        .child(label),
                )
                .children(caption.map(|caption| {
                    div()
                        .min_w_0()
                        .flex_1()
                        .text_ellipsis()
                        .text_align(TextAlign::Right)
                        .text_size(chrome.text(TYPE_CAPTION))
                        .text_color(chrome.palette.text_muted)
                        .child(caption)
                })),
        )
}

pub fn hairline(chrome: Chrome) -> Div {
    div()
        .w_full()
        .h(px(0.5))
        .flex_shrink_0()
        .bg(chrome.palette.border)
}

pub fn search_field(input: Input, chrome: Chrome) -> Input {
    let fill = chrome.palette.surface;
    Styled::h(
        input
            .small()
            .appearance(true)
            .bordered(true)
            .bg(fill)
            .border_color(chrome.palette.input_border)
            .rounded(chrome.geo(RADIUS_SELECTION)),
        chrome.control(SEARCH_FIELD_HEIGHT),
    )
    .text_size(chrome.text(TYPE_BODY))
    .line_height(relative(1.3))
}

/// Heading scale for ACP markdown. One rem is the chat body size.
/// The top padding is what remains after the previous paragraph gap, matching a collapsed margin.
pub fn chat_heading(level: u8) -> StyleRefinement {
    let (scale, line, gap) = match level {
        1 => (PROSE_H1_SCALE, PROSE_H1_LINE, PROSE_H1_GAP),
        2 => (PROSE_H2_SCALE, PROSE_H2_LINE, PROSE_H2_GAP),
        3 => (PROSE_H3_SCALE, PROSE_H3_LINE, PROSE_H3_GAP),
        4 => (PROSE_H4_SCALE, PROSE_H4_LINE, PROSE_H4_GAP),
        5 => (PROSE_H5_SCALE, PROSE_H5_LINE, PROSE_H5_GAP),
        _ => (PROSE_H6_SCALE, PROSE_H6_LINE, PROSE_H6_GAP),
    };
    StyleRefinement::default()
        .text_size(rems(scale))
        .line_height(relative(line))
        .pt(rems((scale * gap - PROSE_PARAGRAPH_GAP).max(0.)))
        .pb(rems(PROSE_PARAGRAPH_GAP))
}
