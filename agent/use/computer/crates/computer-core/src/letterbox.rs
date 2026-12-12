//! Fixed model canvas. Source pixels sit inside it; padding is not a click target.

pub const CANVAS_WIDTH: u32 = 1280;
pub const CANVAS_HEIGHT: u32 = 800;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Letterbox {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Letterbox {
    /// Fit a source image inside the 1280×800 canvas, centered.
    pub fn fit(source_width: u32, source_height: u32) -> Option<Self> {
        if source_width == 0 || source_height == 0 {
            return None;
        }
        let scale = (f64::from(CANVAS_WIDTH) / f64::from(source_width))
            .min(f64::from(CANVAS_HEIGHT) / f64::from(source_height));
        let width = (f64::from(source_width) * scale).round() as u32;
        let height = (f64::from(source_height) * scale).round() as u32;
        let width = width.clamp(1, CANVAS_WIDTH);
        let height = height.clamp(1, CANVAS_HEIGHT);
        Some(Self {
            x: (CANVAS_WIDTH - width) / 2,
            y: (CANVAS_HEIGHT - height) / 2,
            width,
            height,
        })
    }

    /// The whole image is the click target. Used when a capture is not padded.
    pub fn identity(width: u32, height: u32) -> Self {
        Self {
            x: 0,
            y: 0,
            width,
            height,
        }
    }

    /// Canvas pixel to a fraction of the source image. Padding and the canvas edge return none.
    pub fn normalized(self, x: u32, y: u32) -> Option<(f64, f64)> {
        if self.width == 0 || self.height == 0 {
            return None;
        }
        if x < self.x || y < self.y || x >= self.x + self.width || y >= self.y + self.height {
            return None;
        }
        Some((
            f64::from(x - self.x) / f64::from(self.width),
            f64::from(y - self.y) / f64::from(self.height),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_window_uses_the_full_canvas_width() {
        let box_ = Letterbox::fit(1600, 900).unwrap();
        assert_eq!(box_.width, 1280);
        assert_eq!(box_.height, 720);
        assert_eq!(box_.x, 0);
        assert_eq!(box_.y, 40);
        assert_eq!(box_.normalized(0, 39), None);
        let (x, y) = box_.normalized(0, 40).unwrap();
        assert_eq!((x, y), (0.0, 0.0));
        let (x, y) = box_.normalized(1279, 759).unwrap();
        assert!(x > 0.99 && y > 0.99);
        assert_eq!(box_.normalized(1279, 760), None);
    }

    #[test]
    fn square_window_is_centered_horizontally() {
        let box_ = Letterbox::fit(100, 100).unwrap();
        assert_eq!(box_.height, 800);
        assert_eq!(box_.width, 800);
        assert_eq!(box_.y, 0);
        assert_eq!(box_.x, 240);
        assert_eq!(box_.normalized(239, 0), None);
        assert_eq!(box_.normalized(240, 0).unwrap().0, 0.0);
    }

    #[test]
    fn identity_box_matches_the_source_pixel_fraction() {
        let box_ = Letterbox::identity(640, 400);
        assert_eq!(box_.normalized(320, 100).unwrap(), (0.5, 0.25));
        assert_eq!(box_.normalized(640, 0), None);
    }
}
