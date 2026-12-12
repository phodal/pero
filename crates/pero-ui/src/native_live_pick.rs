//! Interactive, user-owned selection. Poll once per completed inspection.
//! Mouse motion never submits a screenshot request.
use crate::native_connectors::NativeConnectors;
use gpui_kit::*;
use pero_contracts::{computer_runtime::PickHit, i18n::text};
use serde_json::json;
use std::{
    ffi::{CString, c_char},
    sync::Arc,
    time::Duration,
};

#[derive(Debug)]
pub(super) struct SetupRequired(String);

impl std::fmt::Display for SetupRequired {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

pub(super) fn request(
    owner: &NativeConnectors,
    request: serde_json::Value,
) -> anyhow::Result<serde_json::Value> {
    let reply = owner.request(request)?;
    if let Some(message) = reply["message"].as_str() {
        if reply["code"] == "COMPUTER_SETUP_REQUIRED" {
            return Err(anyhow::Error::msg(SetupRequired(message.to_owned())));
        }
        anyhow::bail!("{message}");
    }
    Ok(reply)
}

#[repr(C)]
#[derive(Copy, Clone)]
struct Pointer {
    x: f64,
    y: f64,
    end_x: f64,
    end_y: f64,
    state: i32,
    add: bool,
}
unsafe extern "C" {
    fn pero_pick_begin(help: *const c_char);
    fn pero_pick_pointer() -> Pointer;
    fn pero_pick_highlight(pid: i32, id: u32, window: *const f64, rect: *const f64);
    fn pero_pick_end();
    fn pero_pick_consume();
    fn pero_pick_status(count: usize, message: *const c_char);
}
struct Panels;
impl Drop for Panels {
    fn drop(&mut self) {
        unsafe { pero_pick_end() }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Selection {
    pub hit: PickHit,
    pub drag: Option<[f64; 4]>,
}

fn drag(p: Pointer, [x, y, w, h]: [f64; 4]) -> Option<[f64; 4]> {
    let right = p.end_x.clamp(x, x + w);
    let bottom = p.end_y.clamp(y, y + h);
    let width = (p.x - right).abs();
    let height = (p.y - bottom).abs();
    (width >= 4. && height >= 4.).then_some([right.min(p.x), bottom.min(p.y), width, height])
}

pub(super) async fn choose(
    owner: &Arc<NativeConnectors>,
    locale: &str,
    cx: &mut AsyncApp,
) -> anyhow::Result<Option<(Selection, Vec<crate::native_screen_picker::ScreenPick>)>> {
    let mut pinned = Vec::new();
    let help = CString::new(text(locale, "computer.pick_live"))?;
    unsafe { pero_pick_begin(help.as_ptr()) };
    let _panels = Panels;
    #[cfg(feature = "native-probe")]
    let mut clicks = if std::env::var("PERO_NATIVE_PICK_PROBE").as_deref() == Ok("live")
        && std::env::args().nth(3).as_deref() == Some("appshot")
    {
        let receipt = std::path::PathBuf::from(std::env::args().nth(2).unwrap());
        serde_json::from_slice::<Vec<[f64; 2]>>(&std::fs::read(receipt.with_extension("point"))?)?
    } else {
        vec![]
    };
    loop {
        #[cfg(feature = "native-probe")]
        if let Some([x, y]) = clicks.pop() {
            unsafe extern "C" {
                fn pero_probe_selection(x: f64, y: f64, shift: bool) -> bool;
            }
            anyhow::ensure!(
                unsafe { pero_probe_selection(x, y, !clicks.is_empty()) },
                "Missing fixture panel"
            );
        }
        let p = unsafe { pero_pick_pointer() };
        if p.state < 0 {
            return Ok(None);
        }
        let connector = owner.clone();
        let response = cx
            .background_executor()
            .spawn(async move {
                request(
                    &connector,
                    json!({"operation":"inspect_pick","point":[p.x,p.y]}),
                )
            })
            .await;
        let current = unsafe { pero_pick_pointer() };
        if current.state < 0 {
            return Ok(None);
        }
        if p.x != current.x || p.y != current.y {
            continue;
        }
        let hit = serde_json::from_value::<Option<PickHit>>(response?["hit"].clone())?;
        if let Some(hit) = hit {
            let drag = drag(current, hit.window);
            let rect = drag.or(hit.rect).unwrap_or(hit.window);
            unsafe {
                pero_pick_highlight(hit.pid, hit.window_id, hit.window.as_ptr(), rect.as_ptr())
            };
            if current.state == 2 {
                let selected = Selection { hit, drag };
                if !current.add {
                    return Ok(Some((selected, pinned)));
                }
                // Consume this release before waiting. The next press belongs to the next pick.
                unsafe { pero_pick_consume() };
                if pinned.len() >= 7 {
                    let limit = CString::new(text(locale, "computer.pick_limit"))?;
                    unsafe { pero_pick_status(pinned.len(), limit.as_ptr()) };
                    continue;
                }
                let owner = owner.clone();
                let pick = cx
                    .background_executor()
                    .spawn(async move {
                        let reply = request(&owner, json!({"operation":"capture_pick","hit":hit}))?;
                        Ok::<_, anyhow::Error>(crate::native_screen_picker::ScreenPick::pin(
                            serde_json::from_value(reply)?,
                            selected,
                        ))
                    })
                    .await;
                if unsafe { pero_pick_pointer() }.state < 0 {
                    return Ok(None);
                }
                match pick {
                    Ok(Some(item)) => {
                        pinned.push(item);
                        unsafe { pero_pick_status(pinned.len(), std::ptr::null()) };
                    }
                    Err(e) if e.is::<SetupRequired>() => return Err(e),
                    _ => {
                        let failed = CString::new(text(locale, "computer.pick_failed"))?;
                        unsafe { pero_pick_status(pinned.len(), failed.as_ptr()) };
                    }
                }
            }
        } else {
            unsafe { pero_pick_highlight(0, 0, [0.; 4].as_ptr(), [0.; 4].as_ptr()) };
            if current.state == 2 {
                let failed = CString::new(text(locale, "computer.pick_failed"))?;
                unsafe {
                    pero_pick_consume();
                    pero_pick_status(pinned.len(), failed.as_ptr());
                }
            }
        }
        cx.background_executor()
            .timer(Duration::from_millis(33))
            .await;
    }
}

#[cfg(test)]
mod tests {
    use super::{Pointer, drag};
    #[test]
    fn drag_stays_on_source_window() {
        let p = Pointer {
            x: -200.,
            y: 100.,
            end_x: -400.,
            end_y: -300.,
            state: 2,
            add: false,
        };
        assert_eq!(
            drag(p, [-350., -100., 600., 400.]),
            Some([-350., -100., 150., 200.])
        );
        assert_eq!(
            drag(Pointer { end_x: -201., ..p }, [-350., -100., 600., 400.]),
            None
        );
    }
}
