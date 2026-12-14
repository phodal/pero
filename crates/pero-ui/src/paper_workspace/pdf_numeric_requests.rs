//! Requests tied to an exact figure selection.
use super::{Context, PaperWorkspace};
use crate::paper_workspace::model::{numeric_extract_request, numeric_freeze_request, numeric_path, numeric_reference_report_path, numeric_report_path, parse_numeric_report, parse_numeric_snapshot};

impl PaperWorkspace {
    pub(in crate::paper_workspace::view) fn load_numeric(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(path) = numeric_path(&id) else { return };
        self.interrupt_values();
        let Some(reading) = self.reading.as_mut() else { return };
        let generation = reading.generation;
        let paper_id = reading.id.clone();
        reading.numeric_id = Some(id);
        reading.numeric = None;
        reading.numeric_note = None;
        reading.numeric_busy = true;
        reading.numeric_extracting = false;
        reading.numeric_freezing = false;
        reading.numeric_reporting = false;
        reading.numeric_report = None;
        let request = self.numeric_generation();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_numeric_snapshot(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.numeric_generation() != request { return; }
                let Some(reading) = this.reading.as_mut() else { return };
                if reading.generation != generation || reading.id != paper_id { return; }
                reading.numeric_busy = false;
                reading.numeric_extracting = false;
                reading.numeric_freezing = false;
                reading.numeric_reporting = false;
                let fresh = match loaded {
                    Ok(snapshot) => { reading.numeric = Some(snapshot); reading.numeric_note = None; true }
                    Err(error) => { reading.numeric_note = Some(error); false }
                };
                if fresh { this.values.extraction_index = None; this.values.assessment_index = None; this.touch_numeric(); this.load_extraction_crop(cx); }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn extract_numeric(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(body) = numeric_extract_request(&id) else { return };
        let Some(path) = numeric_path(&id) else { return };
        let Some(reading) = self.reading.as_mut() else { return };
        if reading.numeric_busy { return; }
        let generation = reading.generation;
        let paper_id = reading.id.clone();
        reading.numeric_id = Some(id);
        reading.numeric_note = None;
        reading.numeric_busy = true;
        reading.numeric_extracting = true;
        reading.numeric_freezing = false;
        reading.numeric_reporting = false;
        reading.numeric_report = None;
        let request = self.numeric_generation();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                apps.app_api("paper-agent", "POST", "/api/numeric/extract", body).map_err(|error| error.to_string())?;
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_numeric_snapshot(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.numeric_generation() != request { return; }
                let Some(reading) = this.reading.as_mut() else { return };
                if reading.generation != generation || reading.id != paper_id { return; }
                reading.numeric_busy = false;
                reading.numeric_extracting = false;
                reading.numeric_freezing = false;
                reading.numeric_reporting = false;
                let fresh = match loaded {
                    Ok(snapshot) => { reading.numeric = Some(snapshot); reading.numeric_note = None; true }
                    Err(error) => { reading.numeric_note = Some(error); false }
                };
                if fresh { this.values.extraction_index = None; this.values.assessment_index = None; this.touch_numeric(); this.load_extraction_crop(cx); }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn freeze_numeric(&mut self, assessment_id: String, cx: &mut Context<Self>) {
        let Some(body) = numeric_freeze_request(&assessment_id) else { return };
        let Some(reading) = self.reading.as_mut() else { return };
        let Some(path) = reading.numeric_id.as_deref().and_then(numeric_path) else { return };
        if reading.numeric_busy { return; }
        let path = path.clone();
        let generation = reading.generation;
        let paper_id = reading.id.clone();
        reading.numeric_note = None;
        reading.numeric_busy = true;
        reading.numeric_extracting = false;
        reading.numeric_freezing = true;
        reading.numeric_reporting = false;
        reading.numeric_report = None;
        let request = self.numeric_generation();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                apps.app_api("paper-agent", "POST", "/api/numeric/freeze", body).map_err(|error| error.to_string())?;
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_numeric_snapshot(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.numeric_generation() != request { return; }
                let Some(reading) = this.reading.as_mut() else { return };
                if reading.generation != generation || reading.id != paper_id { return; }
                reading.numeric_busy = false;
                reading.numeric_freezing = false;
                reading.numeric_reporting = false;
                let saved = match loaded {
                    Ok(snapshot) => { reading.numeric = Some(snapshot); reading.numeric_note = None; true }
                    Err(error) => { reading.numeric_note = Some(error); false }
                };
                if saved { this.values.assessment_index = None; }
                cx.notify();
            });
        }).detach();
    }

    pub(in crate::paper_workspace::view) fn load_numeric_report(&mut self, id: String, frozen: bool, cx: &mut Context<Self>) {
        let Some(path) = (if frozen { numeric_reference_report_path(&id) } else { numeric_report_path(&id) }) else { return };
        let Some(reading) = self.reading.as_mut() else { return };
        if reading.numeric_busy { return; }
        let generation = reading.generation;
        let paper_id = reading.id.clone();
        reading.numeric_note = None;
        reading.numeric_busy = true;
        reading.numeric_extracting = false;
        reading.numeric_freezing = false;
        reading.numeric_reporting = true;
        reading.numeric_report = None;
        let request = self.numeric_generation();
        let apps = crate::native::apps();
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_executor().spawn(async move {
                let bytes = apps.app_api("paper-agent", "GET", &path, Vec::new()).map_err(|error| error.to_string())?;
                parse_numeric_report(&bytes)
            }).await;
            let _ = this.update(cx, |this, cx| {
                if this.numeric_generation() != request { return; }
                let Some(reading) = this.reading.as_mut() else { return };
                if reading.generation != generation || reading.id != paper_id { return; }
                reading.numeric_busy = false;
                reading.numeric_reporting = false;
                match loaded {
                    Ok(report) => { reading.numeric_report = Some(report); reading.numeric_note = None; }
                    Err(error) => reading.numeric_note = Some(error),
                }
                cx.notify();
            });
        }).detach();
    }
}
