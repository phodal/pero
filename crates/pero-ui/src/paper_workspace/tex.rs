//! Saved TeX source files and an already compiled preview.
use super::super::model::{is_identity, parse_tex, parse_tex_job, parse_tex_location, tex_compile_request, tex_job_path, tex_locate_path, tex_path, tex_point_request, TexJobStatus, TexOverview};

#[derive(Clone)]
pub(super) struct TexNav {
    pub(super) paper_id: String,
    pub(super) bundle_id: String,
    pub(super) preview_id: String,
}
use super::PaperWorkspace;
use gpui_kit::{component::Disableable, prelude::*, *};
use pero_theme::{ActionKind, Chrome, SPACE_8, action_button};

impl PaperWorkspace {
    pub(super) fn load_tex(&mut self, paper_id: String, generation: u64, cx: &mut Context<Self>) {
        let Some(path) = tex_path(&paper_id) else {
            return;
        };
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                    parse_tex(&bytes)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let current = this.reading.as_ref().is_some_and(|reading| reading.generation == generation && reading.id == paper_id);
                if !current {
                    return;
                }
                if let Ok(tex) = loaded {
                    let preview_id = tex.preview.as_ref().map(|preview| preview.id.clone()).unwrap_or_default();
                    if tex.navigable && tex_locate_path(&preview_id).is_some() {
                        this.tex_nav = Some(TexNav { paper_id: paper_id.clone(), bundle_id: tex.bundle_id.clone(), preview_id });
                    } else if this.tex_nav.as_ref().is_some_and(|nav| nav.paper_id == paper_id) {
                        this.tex_nav = None;
                    }
                    if tex.available || tex.preview.is_some() || !tex.entries.is_empty() {
                        if let Some(reading) = this.reading.as_mut() {
                            reading.tex = Some(tex);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn tex_bar(&self, tex: &TexOverview, previewing: bool, cx: &mut Context<Self>) -> AnyElement {
        let chrome = Chrome::from_app(cx);
        let files = tex.entries.iter().map(|entry| entry.path.as_str()).filter(|path| !path.is_empty()).collect::<Vec<_>>().join(", ");
        let choices: Vec<(String, String)> = tex.entries.iter().filter(|entry| !entry.id.is_empty()).map(|entry| (entry.id.clone(), entry.path.clone())).collect();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(chrome.geo(SPACE_8))
            .when(!files.is_empty(), |el| el.child(div().text_color(chrome.palette.text_muted).child(files)))
            .when(tex.engine && tex.preview.is_none() && !choices.is_empty(), |el| {
                let bundle = tex.bundle_id.clone();
                let resource = tex.resource_id.clone();
                let named = choices.len() > 1;
                el.children(choices.iter().enumerate().map(|(index, (entry, path))| {
                    let (bundle, resource, entry) = (bundle.clone(), resource.clone(), entry.clone());
                    let label = if named && !path.is_empty() { format!("{} {}", self.t("paper.tex.compile"), path) } else { self.t(if self.tex_busy { "paper.tex.compiling" } else { "paper.tex.compile" }).to_string() };
                    action_button(SharedString::from(format!("paper-tex-compile-{index}")), label, ActionKind::Primary, chrome, cx).disabled(self.tex_busy).on_click(cx.listener(move |this, _, _, cx| this.compile_tex(bundle.clone(), resource.clone(), entry.clone(), cx)))
                }))
            })
            .when(tex.engine && tex.preview.is_some() && !tex.source_map, |el| {
                let entry = if is_identity(&tex.preview_entry_id) { tex.preview_entry_id.clone() } else { tex.entry_id.clone() };
                let bundle = tex.bundle_id.clone();
                let resource = tex.resource_id.clone();
                el.when(is_identity(&entry), |el| {
                    el.child(action_button("paper-tex-rebuild", self.t(if self.tex_busy { "paper.tex.compiling" } else { "paper.tex.rebuild" }), ActionKind::Primary, chrome, cx).disabled(self.tex_busy).on_click(cx.listener(move |this, _, _, cx| this.compile_tex(bundle.clone(), resource.clone(), entry.clone(), cx))))
                })
            })
            .when(!tex.engine && tex.available && tex.preview.is_none(), |el| el.child(div().text_color(chrome.palette.text_muted).child(self.t("paper.tex.engine"))))
            .when_some(self.tex_note.clone(), |el, note| el.child(div().text_color(chrome.palette.text_muted).child(note)))
            .when(previewing && tex.navigable, |el| {
                let preview_id = tex.preview.as_ref().map(|preview| preview.id.clone()).unwrap_or_default();
                let page = self.reading.as_ref().map(|reading| reading.pdf_page).unwrap_or(1);
                el.child(action_button("paper-tex-top", self.t("paper.tex.top"), ActionKind::Ghost, chrome, cx).disabled(self.tex_busy).on_click({
                    let preview_id = preview_id.clone();
                    cx.listener(move |this, _, _, cx| this.locate_tex_point(preview_id.clone(), page, 0.5, 0.15, cx))
                })).child(action_button("paper-tex-source", self.t("paper.tex.source"), ActionKind::Ghost, chrome, cx).disabled(self.tex_busy).on_click({
                    let preview_id = preview_id.clone();
                    cx.listener(move |this, _, _, cx| this.locate_tex_point(preview_id.clone(), page, 0.5, 0.5, cx))
                })).child(action_button("paper-tex-bottom", self.t("paper.tex.bottom"), ActionKind::Ghost, chrome, cx).disabled(self.tex_busy).on_click(cx.listener(move |this, _, _, cx| this.locate_tex_point(preview_id.clone(), page, 0.5, 0.85, cx))))
            })
            .when(tex.preview.is_some(), |el| {
                el.child(
                    action_button("paper-tex-preview", self.t(if previewing { "paper.tex.pdf" } else { "paper.tex.preview" }), ActionKind::Ghost, chrome, cx)
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(reading) = this.reading.as_mut() {
                                reading.tex_preview = !reading.tex_preview;
                                reading.pdf_page = 1;
                            }
                            cx.notify();
                        })),
                )
            })
            .into_any_element()
    }

    fn compile_tex(&mut self, bundle_id: String, resource_id: String, entry_id: String, cx: &mut Context<Self>) {
        if self.tex_busy { return; }
        let Some(path) = self.reading.as_ref().and_then(|reading| tex_path(&reading.id)) else { return; };
        let Some(body) = tex_compile_request(&bundle_id, &resource_id, &entry_id) else { return; };
        let paper_id = self.reading.as_ref().map(|reading| reading.id.clone()).unwrap_or_default();
        let generation = self.reading.as_ref().map(|reading| reading.generation).unwrap_or(0);
        self.tex_busy = true;
        self.tex_note = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let started = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", &path, body).map_err(|error| error.to_string())?;
                parse_tex_job(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                match started {
                    Ok(job) => this.watch_tex(paper_id, generation, job, cx),
                    Err(error) => { this.tex_busy = false; this.tex_note = Some(error); cx.notify(); }
                }
            });
        }).detach();
    }

    fn watch_tex(&mut self, paper_id: String, generation: u64, job: super::super::model::TexJob, cx: &mut Context<Self>) {
        if job.status != TexJobStatus::Running {
            self.finish_tex(paper_id, generation, job, cx);
            return;
        }
        let Some(path) = tex_job_path(&job.id) else { self.tex_busy = false; return; };
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(700)).await;
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_tex_job(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                match loaded {
                    Ok(job) => this.watch_tex(paper_id, generation, job, cx),
                    Err(error) => { this.tex_busy = false; this.tex_note = Some(error); cx.notify(); }
                }
            });
        }).detach();
    }

    fn finish_tex(&mut self, paper_id: String, generation: u64, job: super::super::model::TexJob, cx: &mut Context<Self>) {
        self.tex_busy = false;
        if job.status == TexJobStatus::Failed {
            self.tex_note = Some(if job.error.is_empty() { self.t("paper.tex.failed").to_string() } else { job.error });
        } else if let Some(reading) = self.reading.as_mut().filter(|reading| reading.generation == generation && reading.id == paper_id) {
            if let Some(preview) = job.preview {
                if let Some(tex) = reading.tex.as_mut() {
                    tex.preview_entry = job.preview_entry;
                    tex.preview = Some(preview);
                    reading.tex_preview = true;
                }
            }
            self.tex_note = None;
            self.load_tex(paper_id, generation, cx);
        }
        cx.notify();
    }

    pub(super) fn locate_tex_point(&mut self, preview_id: String, page: u32, x: f64, y: f64, cx: &mut Context<Self>) {
        if self.tex_busy { return; }
        let Some(path) = tex_locate_path(&preview_id) else { return; };
        let Some(body) = tex_point_request(page, x, y) else { return; };
        self.tex_busy = true;
        self.tex_note = None;
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let located = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "POST", &path, body).map_err(|error| error.to_string())?;
                parse_tex_location(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                this.tex_busy = false;
                match located {
                    Ok(location) => {
                        this.tex_note = Some(if location.path.is_empty() { location.line.to_string() } else { format!("{}:{}", location.path, location.line) });
                        let same_bundle = this.tex_nav.as_ref().is_some_and(|nav| this.bundle.as_ref().is_some_and(|bundle| bundle.id == nav.bundle_id));
                        if same_bundle { this.show_source_line(location.member_id, location.line, cx); }
                    }
                    Err(error) => this.tex_note = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn open_compiled_page(&mut self, paper_id: String, page: u32, cx: &mut Context<Self>) {
        let bundle = self.bundle.clone();
        self.open_saved_paper(paper_id, cx);
        self.bundle = bundle;
        if let Some(reading) = self.reading.as_mut() {
            reading.pdf_page = page.max(1);
            reading.tex_preview = true;
        }
        cx.notify();
    }
}
