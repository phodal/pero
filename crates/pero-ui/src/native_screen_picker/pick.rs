use super::*;

pub(super) struct FrozenWindow {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) title: String,
    pub(super) selection: ScreenSelection,
    pub(super) pixels: image::DynamicImage,
}
impl FrozenWindow {
    pub(super) fn decode(
        shot: ComputerAppshotResponse,
        live: Option<crate::native_live_pick::Selection>,
    ) -> Option<Self> {
        let ComputerAppshotResponse::Appshot {
            surface:
                Some(PickSurface {
                    window: [x, y, w, h],
                    content: [left, top, width, height],
                    regions,
                }),
            title,
            image,
            ..
        } = shot
        else {
            return None;
        };
        let Some(data) = STANDARD
            .decode(image.data)
            .ok()
            .and_then(|b| image::load_from_memory(&b).ok())
            .filter(|d| {
                width > 0
                    && height > 0
                    && left.saturating_add(width) <= d.width()
                    && top.saturating_add(height) <= d.height()
                    && w > 0.
                    && h > 0.
            })
        else {
            return None;
        };
        let pixels = data.crop_imm(left, top, width, height);
        let bounds = Rect { x: 0., y: 0., w, h };
        let regions = regions
            .into_iter()
            .map(|r| (Rect::from(r.rect), r.label))
            .filter(|(r, _)| {
                bounds.contains(*r) && r.w >= 3. && r.h >= 3. && r.w * r.h < w * h * 0.95
            })
            .collect();
        let mut selection = ScreenSelection {
            bounds,
            regions,
            luma: pixels.to_luma8(),
            selected: vec![],
            start: None,
            hover: None,
        };
        if let Some(live) = live {
            let local = |[a, b, w, h]: [f64; 4]| Rect {
                x: a - x,
                y: b - y,
                w,
                h,
            };
            let [a, b] = live.hit.point;
            let r = live
                .drag
                .map(local)
                .or_else(|| selection.candidate(a - x, b - y))
                .or_else(|| live.hit.rect.map(local))
                .filter(|r| bounds.contains(*r) && r.w >= 3. && r.h >= 3.);
            if let Some(r) = r {
                selection.select(r, false);
            }
        }

        Some(Self {
            x,
            y,
            title,
            selection,
            pixels,
        })
    }
}

/// A pinned selection retains just its crop, never another entire window.
#[derive(Clone)]
pub(crate) struct ScreenPick {
    pub(super) label: String,
    body: String,
    png: String,
    pub(super) preview: Arc<Image>,
}
impl ScreenPick {
    pub(crate) fn pin(
        shot: ComputerAppshotResponse,
        live: crate::native_live_pick::Selection,
    ) -> Option<Self> {
        let window = FrozenWindow::decode(shot, Some(live))?;
        Self::crop(
            &window.title,
            &window.selection,
            &window.pixels,
            *window.selection.selected.first()?,
        )
    }
    pub(super) fn crop(
        title: &str,
        selection: &ScreenSelection,
        pixels: &image::DynamicImage,
        r: Rect,
    ) -> Option<Self> {
        let (x, y, w, h) = r.pixels(selection.bounds, pixels.width(), pixels.height());
        let mut data = Cursor::new(vec![]);
        pixels
            .crop_imm(x, y, w, h)
            .write_to(&mut data, image::ImageFormat::Png)
            .ok()?;
        let bytes = data.into_inner();
        Some(Self {
            label: title.into(),
            body: selection.content(r),
            png: STANDARD.encode(&bytes),
            preview: Arc::new(Image::from_bytes(ImageFormat::Png, bytes)),
        })
    }
    pub(super) fn append(self, images: bool, refs: &mut Vec<ContextReference>) -> bool {
        let source = format!("screen-pick:{}", uuid::Uuid::new_v4());
        if !self.body.is_empty() {
            refs.push(ContextReference {
                id: format!("{source}:text"),
                label: self.label.clone(),
                source: source.clone(),
                kind: ContextKind::Selection,
                content: ContextContent::Text { text: self.body },
            });
        } else if !images {
            return false;
        }
        if images {
            refs.push(ContextReference {
                id: format!("{source}:image"),
                label: self.label,
                source,
                kind: ContextKind::Image,
                content: ContextContent::Image {
                    data: self.png,
                    mime_type: "image/png".into(),
                },
            });
        }
        true
    }
}
