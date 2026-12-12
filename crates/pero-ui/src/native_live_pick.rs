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
    fn pero_pick_highlight(pid: i32, window: *const f64, rect: *const f64);
    fn pero_pick_end();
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
) -> anyhow::Result<Option<Selection>> {
    let help = CString::new(text(locale, "computer.pick_live"))?;
    unsafe { pero_pick_begin(help.as_ptr()) };
    let _panels = Panels;
    #[cfg(feature = "native-probe")]
    if std::env::var("PERO_NATIVE_PICK_PROBE").as_deref() == Ok("live")
        && std::env::args().nth(3).as_deref() == Some("appshot")
    {
        unsafe extern "C" {
            fn pero_probe_selection(x: f64, y: f64) -> bool;
        }
        let receipt = std::path::PathBuf::from(std::env::args().nth(2).unwrap());
        let [x, y]: [f64; 2] =
            serde_json::from_slice(&std::fs::read(receipt.with_extension("point"))?)?;
        anyhow::ensure!(
            unsafe { pero_probe_selection(x, y) },
            "No picker on the fixture display"
        );
    }
    loop {
        let p = unsafe { pero_pick_pointer() };
        if p.state < 0 {
            return Ok(None);
        }
        let connector = owner.clone();
        let response = cx
            .background_executor()
            .spawn(async move {
                connector.request(json!({"operation":"inspect_pick","point":[p.x,p.y]}))
            })
            .await?;
        if let Some(message) = response["message"].as_str() {
            anyhow::bail!("{message}")
        }
        let hit = serde_json::from_value::<Option<PickHit>>(response["hit"].clone())?;
        let current = unsafe { pero_pick_pointer() };
        if current.state < 0 {
            return Ok(None);
        }
        if p.x != current.x || p.y != current.y {
            continue;
        }
        if let Some(hit) = hit {
            let drag = drag(current, hit.window);
            let rect = drag.or(hit.rect).unwrap_or(hit.window);
            unsafe { pero_pick_highlight(hit.pid, hit.window.as_ptr(), rect.as_ptr()) };
            if current.state == 2 {
                return Ok(Some(Selection { hit, drag }));
            }
        } else {
            unsafe { pero_pick_highlight(0, [0.; 4].as_ptr(), [0.; 4].as_ptr()) };
            if current.state == 2 {
                anyhow::bail!("{}", text(locale, "computer.pick_failed"));
            }
        }
        cx.background_executor()
            .timer(Duration::from_millis(33))
            .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
