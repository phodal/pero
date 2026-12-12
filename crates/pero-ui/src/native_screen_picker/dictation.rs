use super::*;
use std::ffi::{CStr, CString, c_char, c_void};

unsafe extern "C" {
    fn pero_dictate(locale: *const c_char) -> *mut c_void;
    fn pero_transcript(session: *mut c_void, state: *mut i32) -> *const c_char;
    fn pero_stop_dictation(session: *mut c_void);
}
struct Dictation(*mut c_void);
impl Drop for Dictation {
    fn drop(&mut self) {
        unsafe { pero_stop_dictation(self.0) }
    }
}
impl ScreenPicker {
    pub(super) fn toggle_dictation(&mut self, win: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.focus(win, cx));
        cx.notify();
        if self.listening.take().is_some() {
            return;
        }
        let locale = CString::new(self.locale.as_str()).unwrap_or_default();
        let session = Dictation(unsafe { pero_dictate(locale.as_ptr()) });
        let failed = text(&self.locale, "computer.dictation_failed");
        if session.0.is_null() {
            self.error = Some(failed.into());
            return;
        }
        self.error = None;
        let initial = self.input.read(cx).value().to_string();
        let mut shown = initial.clone();
        self.listening = Some(cx.spawn_in(win, async move |this, cx| {
            let session = session;
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(120))
                    .await;
                let mut state = 0;
                let bytes = unsafe { pero_transcript(session.0, &mut state) };
                let phrase = (!bytes.is_null()).then(|| {
                    unsafe { CStr::from_ptr(bytes) }
                        .to_string_lossy()
                        .into_owned()
                });
                if !this
                    .update_in(cx, |view, win, cx| {
                        // A manual edit ends dictation and always wins over an interim result.
                        if view.input.read(cx).value().as_ref() != shown.as_str() {
                            state = 2;
                        } else if let Some(phrase) = phrase {
                            let next = format!("{initial}{phrase}");
                            if next != shown {
                                view.input
                                    .update(cx, |v, cx| v.set_value(next.clone(), win, cx));
                                shown = next;
                            }
                        }
                        if state < 0 {
                            view.error = Some(failed.into());
                        }
                        if state < 0 || state == 2 {
                            view.listening = None;
                            cx.notify();
                            return false;
                        }
                        true
                    })
                    .unwrap_or(false)
                {
                    break;
                }
            }
        }));
    }
}
