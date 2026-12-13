use super::*;
use std::ffi::{CStr, CString, c_char, c_void};

unsafe extern "C" {
    fn pero_dictate(locale: *const c_char) -> *mut c_void;
    fn pero_transcript(session: *mut c_void, state: *mut i32) -> *const c_char;
    fn pero_stop_dictation(session: *mut c_void);
}
pub(super) struct Dictation {
    session: *mut c_void,
    initial: String,
    shown: String,
    _poll: Task<()>,
}
impl Drop for Dictation {
    fn drop(&mut self) {
        unsafe { pero_stop_dictation(self.session) }
    }
}

fn append_phrase(initial: &str, phrase: &str) -> String {
    let separate = initial.ends_with(|c: char| c.is_ascii_alphanumeric())
        && phrase.starts_with(|c: char| c.is_ascii_alphanumeric());
    format!("{initial}{}{phrase}", if separate { " " } else { "" })
}

impl ScreenPicker {
    // Stop and Send can run between ticks. Pull the last available text
    // before releasing the session, always preserving a manual edit.
    fn read_dictation(&mut self, win: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(d) = self.listening.as_mut() else {
            return false;
        };
        if self.input.read(cx).value().as_ref() != d.shown.as_str()
            || self
                .input
                .update(cx, |input, cx| input.marked_text_range(win, cx).is_some())
        {
            return false;
        }
        let mut state = 0;
        let bytes = unsafe { pero_transcript(d.session, &mut state) };
        if !bytes.is_null() {
            let phrase = unsafe { CStr::from_ptr(bytes) }.to_string_lossy();
            let next = append_phrase(&d.initial, &phrase);
            if !phrase.is_empty() && next != d.shown {
                self.input
                    .update(cx, |v, cx| v.set_value(next.clone(), win, cx));
                d.shown = next;
            }
        }
        if state < 0 {
            self.error = Some(text(&self.locale, "computer.dictation_failed").into());
        }
        state >= 0 && state != 2
    }

    pub(super) fn stop_dictation(&mut self, win: &mut Window, cx: &mut Context<Self>) {
        self.read_dictation(win, cx);
        self.listening = None;
        cx.notify();
    }

    pub(super) fn toggle_dictation(&mut self, win: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.focus(win, cx));
        if self.listening.is_some() {
            self.stop_dictation(win, cx);
            return;
        }
        cx.notify();
        let locale = CString::new(self.locale.as_str()).unwrap_or_default();
        let session = unsafe { pero_dictate(locale.as_ptr()) };
        if session.is_null() {
            self.error = Some(text(&self.locale, "computer.dictation_failed").into());
            return;
        }
        self.error = None;
        let initial = self.input.read(cx).value().to_string();
        let poll = cx.spawn_in(win, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(120))
                    .await;
                if !this
                    .update_in(cx, |view, win, cx| {
                        if view.read_dictation(win, cx) {
                            return true;
                        }
                        view.listening = None;
                        cx.notify();
                        false
                    })
                    .unwrap_or(false)
                {
                    break;
                }
            }
        });
        self.listening = Some(Dictation {
            session,
            shown: initial.clone(),
            initial,
            _poll: poll,
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn spoken_word_boundaries() {
        for (prefix, phrase, expected) in [
            ("Explain", "this", "Explain this"),
            ("Explain ", "this", "Explain this"),
            ("Explain", ", please", "Explain, please"),
            ("解释", "这个", "解释这个"),
        ] {
            assert_eq!(super::append_phrase(prefix, phrase), expected);
        }
    }
}
