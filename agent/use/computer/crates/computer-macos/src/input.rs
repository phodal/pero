//! Native action dispatch against retained observation handles, never a reindexed tree.
use crate::{
    bridge, cursor,
    observation::{self, Snapshot},
    scroll,
    window_input::WindowInput,
};
use computer_core::Window;
use computer_runtime::error;
use pero_contracts::computer_use::*;
use point_computer_core::types::MouseButton;
use point_computer_macos::ffi;

pub fn execute(
    app: &Window,
    snapshot: &Snapshot,
    action: ComputerAction,
    cancellation: &computer_runtime::Cancellation,
) -> Result<Option<ComputerExecution>, ComputerError> {
    cancellation.wait(std::time::Duration::ZERO)?;
    let mut execution = ComputerExecution {
        route: if action.delivery == ComputerDelivery::Foreground {
            ComputerExecutionRoute::ForegroundEvent
        } else {
            ComputerExecutionRoute::WindowEvent
        },
        semantic_action: None,
    };
    let result = (|| {
        let control = |id: &ComputerRef| {
            let control = snapshot.control(id)?;
            if !observation::belongs(&control.handle, app)
                || ffi::ax_str(&control.handle, "AXRole") != control.public.role
            {
                return Err(error(
                    ComputerErrorCode::StaleObservation,
                    "The observed control no longer belongs to this window",
                ));
            }
            if !ffi::ax_bool(&control.handle, "AXEnabled", true)
                || ffi::ax_str(&control.handle, "AXSubrole") == "AXSecureTextField"
            {
                return Err(error(
                    ComputerErrorCode::Unsupported,
                    "This control is disabled or secure",
                ));
            }
            Ok(control)
        };
        // Value replacement and explicit AX actions need neither geometry nor keyboard focus.
        match &action.input {
            ComputerInput::FocusWindow {} => {
                crate::applications::activate(app.pid)?;
                execution.route = ComputerExecutionRoute::Semantic;
                return ax_result(ffi::ax_perform(&snapshot.window, "AXRaise"));
            }
            ComputerInput::SetValue { element_id, value } => {
                let control = control(element_id)?;
                if !ffi::ax_is_settable(&control.handle, "AXValue") {
                    return Err(error(
                        ComputerErrorCode::Unsupported,
                        "This control's value is read-only",
                    ));
                }
                execution.route = ComputerExecutionRoute::Semantic;
                return ax_result(ffi::ax_set_str(&control.handle, "AXValue", value.as_str()));
            }
            ComputerInput::SelectText {
                element_id,
                selection,
            } => {
                let control = control(element_id)?;
                let value = ffi::ax_str(&control.handle, "AXValue");
                let range = selection.range_in(&value)?;
                execution.route = ComputerExecutionRoute::Semantic;
                return ax_result(ffi::ax_set_range(
                    &control.handle,
                    "AXSelectedTextRange",
                    ffi::CFRange {
                        location: range.start as isize,
                        length: range.length as isize,
                    },
                ));
            }
            ComputerInput::PerformAction { element_id, action } => {
                let control = control(element_id)?;
                let name = observation::semantic_name(*action);
                if !ffi::ax_actions(&control.handle, 32)
                    .iter()
                    .any(|a| a == name)
                {
                    return Err(error(
                        ComputerErrorCode::StaleObservation,
                        "This semantic action is no longer available",
                    ));
                }
                execution.route = ComputerExecutionRoute::Semantic;
                execution.semantic_action = Some(*action);
                return ax_result(ffi::ax_perform(&control.handle, name));
            }
            _ => {}
        }
        let native = bridge::native_window(app);
        let window = WindowInput::new(&native, snapshot.bounds.as_ref())?;
        let point = |p: ComputerPoint| -> Result<(f64, f64), ComputerError> {
            let (x, y) = snapshot.canvas_point(p).ok_or_else(|| {
                error(
                    ComputerErrorCode::Unsupported,
                    "That canvas point is in the screenshot padding. Click the window image.",
                )
            })?;
            Ok((
                window.bounds.x + x * window.bounds.w,
                window.bounds.y + y * window.bounds.h,
            ))
        };
        let location = |anchor: &ComputerAnchor| -> Result<(f64, f64), ComputerError> {
            match anchor {
                ComputerAnchor::Pixel { point: p, .. } => point(*p),
                ComputerAnchor::Element { element_id } => {
                    let control = control(element_id)?;
                    let frame = ffi::ax_frame(&control.handle).ok_or_else(|| {
                        error(
                            ComputerErrorCode::Unsupported,
                            "This control has no input geometry",
                        )
                    })?;
                    let old = control.frame.ok_or_else(|| {
                        error(
                            ComputerErrorCode::StaleObservation,
                            "Observe this control's geometry first",
                        )
                    })?;
                    if frame != (old.x, old.y, old.w, old.h) {
                        return Err(error(
                            ComputerErrorCode::StaleObservation,
                            "The control moved or resized; observe again",
                        ));
                    }
                    Ok((frame.0 + frame.2 / 2., frame.1 + frame.3 / 2.))
                }
            }
        };
        let focus_input = |anchor: &ComputerAnchor| match anchor {
            ComputerAnchor::Element { element_id } => {
                ax_result(ffi::ax_set_true(&control(element_id)?.handle, "AXFocused"))
            }
            ComputerAnchor::Pixel { point: p, .. } => {
                window.click(point(*p)?, MouseButton::Left, 1)
            }
        };
        match action.input {
            ComputerInput::Click {
                anchor,
                button,
                count,
            } => {
                let button = match button {
                    ComputerMouseButton::Left => MouseButton::Left,
                    ComputerMouseButton::Right => MouseButton::Right,
                    ComputerMouseButton::Middle => MouseButton::Middle,
                };
                if let ComputerAnchor::Element { element_id } = &anchor {
                    let control = control(element_id)?;
                    if let Some((x, y, w, h)) = ffi::ax_frame(&control.handle) {
                        point_at((x + w / 2., y + h / 2.));
                    }
                    let advertised = ffi::ax_actions(&control.handle, 32);
                    if let Some(name) =
                        background_ax_click(action.delivery, u8::from(count), button, &advertised)
                    {
                        execution.route = ComputerExecutionRoute::Semantic;
                        execution.semantic_action = Some(if name == "AXPress" {
                            ComputerSemanticAction::Press
                        } else {
                            ComputerSemanticAction::ShowMenu
                        });
                        return ax_result(ffi::ax_perform(&control.handle, name));
                    }
                }
                let location = location(&anchor)?;
                point_at(location);
                if action.delivery == ComputerDelivery::Foreground {
                    window.foreground_click(location, button, count.into())
                } else {
                    window.click(location, button, count.into())
                }
            }
            ComputerInput::TypeText { anchor, text } => {
                focus_input(&anchor)?;
                window.text(text.as_str())
            }
            ComputerInput::Paste {
                anchor,
                text,
                format,
            } => {
                window.require_foreground()?;
                focus_input(&anchor)?;
                crate::paste::paste(app, &window, text.as_str(), format, cancellation)
            }
            ComputerInput::PressKey { anchor, keys } => {
                let key = keys
                    .keys()
                    .iter()
                    .map(|key| match key.as_str() {
                        "ArrowLeft" => "left",
                        "ArrowRight" => "right",
                        "ArrowUp" => "up",
                        "ArrowDown" => "down",
                        other => other,
                    })
                    .collect::<Vec<_>>()
                    .join("+")
                    .to_ascii_lowercase();
                let (code, flags) =
                    point_computer_core::keymap::parse_key(&key).map_err(|failure| {
                        error(ComputerErrorCode::Unsupported, failure.to_string())
                    })?;
                focus_input(&anchor)?;
                window.key(code, flags)
            }
            ComputerInput::Scroll {
                anchor,
                delta_x,
                delta_y,
            } => scroll::pixels(&window, location(&anchor)?, delta_x, delta_y),
            ComputerInput::Drag { from, to, .. } => {
                let from = point(from)?;
                point_at(from);
                window.drag(from, point(to)?, action.delivery, cancellation)
            }
            ComputerInput::Hold {
                anchor,
                button,
                hold_ms,
            } => {
                let button = match button {
                    ComputerMouseButton::Left => MouseButton::Left,
                    ComputerMouseButton::Right => MouseButton::Right,
                    ComputerMouseButton::Middle => MouseButton::Middle,
                };
                let location = location(&anchor)?;
                point_at(location);
                window.hold(
                    location,
                    button,
                    u16::from(hold_ms),
                    action.delivery,
                    cancellation,
                )
            }
            ComputerInput::FocusWindow {} => unreachable!("focus dispatched before geometry"),
            ComputerInput::Move { anchor } => {
                let location = location(&anchor)?;
                point_at(location);
                window.move_to(location, action.delivery)
            }
            ComputerInput::Hover { anchor, dwell_ms } => {
                let location = location(&anchor)?;
                point_at(location);
                window.move_to(location, action.delivery)?;
                cancellation.wait(dwell_ms.duration())
            }
            ComputerInput::SetValue { .. }
            | ComputerInput::SelectText { .. }
            | ComputerInput::PerformAction { .. } => {
                unreachable!("semantic inputs dispatched before geometry")
            }
        }
    })();
    result.map(|()| Some(execution))
}
/// A background single click uses the accessibility action the control advertises.
/// Anything else keeps physical pointer semantics, including middle button and multi-click.
fn point_at(point: (f64, f64)) {
    cursor::show(point.0, point.1);
}
fn background_ax_click(
    delivery: ComputerDelivery,
    count: u8,
    button: MouseButton,
    advertised: &[String],
) -> Option<&'static str> {
    if delivery != ComputerDelivery::Background || count != 1 {
        return None;
    }
    let name = match button {
        MouseButton::Left => "AXPress",
        MouseButton::Right => "AXShowMenu",
        MouseButton::Middle => return None,
    };
    advertised
        .iter()
        .any(|action| action == name)
        .then_some(name)
}
fn ax_result(code: i32) -> Result<(), ComputerError> {
    if code == ffi::AX_ERR_SUCCESS {
        Ok(())
    } else {
        Err(error(
            ComputerErrorCode::Failed,
            format!("The application rejected this accessibility operation (AX {code})"),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_single_click_prefers_the_advertised_accessibility_action() {
        let press = vec!["AXPress".to_owned()];
        let menu = vec!["AXShowMenu".to_owned()];
        let both = vec!["AXPress".to_owned(), "AXShowMenu".to_owned()];
        for (delivery, count, button, advertised, expected) in [
            (
                ComputerDelivery::Background,
                1,
                MouseButton::Left,
                &press,
                Some("AXPress"),
            ),
            (
                ComputerDelivery::Background,
                1,
                MouseButton::Right,
                &menu,
                Some("AXShowMenu"),
            ),
            (
                ComputerDelivery::Background,
                1,
                MouseButton::Left,
                &both,
                Some("AXPress"),
            ),
            (
                ComputerDelivery::Background,
                1,
                MouseButton::Right,
                &both,
                Some("AXShowMenu"),
            ),
            (
                ComputerDelivery::Background,
                1,
                MouseButton::Left,
                &menu,
                None,
            ),
            (
                ComputerDelivery::Background,
                1,
                MouseButton::Middle,
                &both,
                None,
            ),
            (
                ComputerDelivery::Background,
                2,
                MouseButton::Left,
                &press,
                None,
            ),
            (
                ComputerDelivery::Foreground,
                1,
                MouseButton::Left,
                &press,
                None,
            ),
        ] {
            assert_eq!(
                background_ax_click(delivery, count, button, advertised),
                expected
            );
        }
    }
}
