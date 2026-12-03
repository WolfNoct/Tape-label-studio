const ZOOM_LEVELS: &[u32] = &[100, 125, 150, 200, 300, 400];

#[derive(Default)]
pub struct Viewport {
    level: usize,
    pan: [f64; 2],
}

pub struct Placement {
    pub scale: f64,
    pub origin: [f64; 2],
    extent: [f64; 2],
}

impl Viewport {
    pub fn percent(&self) -> u32 {
        ZOOM_LEVELS[self.level]
    }

    pub fn placement(&self, area: [f64; 2], paper: [f64; 2]) -> Placement {
        let fit = (area[0] / paper[0]).min(area[1] / paper[1]).max(0.0);
        let scale = fit * f64::from(self.percent()) / 100.0;
        let spare = std::array::from_fn::<_, 2, _>(|axis| area[axis] - paper[axis] * scale);
        let extent = spare.map(|spare| (-spare).max(0.0));
        let origin = std::array::from_fn(|axis| {
            spare[axis].max(0.0) / 2.0 - self.pan[axis].clamp(0.0, extent[axis])
        });
        Placement {
            scale,
            origin,
            extent,
        }
    }

    pub fn scroll(&mut self, area: [f64; 2], paper: [f64; 2], delta: [f64; 2]) {
        let extent = self.placement(area, paper).extent;
        self.pan =
            std::array::from_fn(|axis| (self.pan[axis] + delta[axis]).clamp(0.0, extent[axis]));
    }

    pub fn zoom(&mut self, area: [f64; 2], paper: [f64; 2], anchor: [f64; 2], steps: i32) {
        let before = self.placement(area, paper);
        let level = (self.level as i32 + steps).clamp(0, ZOOM_LEVELS.len() as i32 - 1) as usize;
        if self.level == level || before.scale == 0.0 {
            return;
        }
        self.level = level;
        let after = self.placement(area, paper);
        self.pan = std::array::from_fn(|axis| {
            let paper_at_anchor = (anchor[axis] - before.origin[axis]) / before.scale;
            (paper_at_anchor * after.scale - anchor[axis]).clamp(0.0, after.extent[axis])
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_preserves_anchor_and_pan_cannot_lose_the_sheet() {
        let mut view = Viewport::default();
        let area = [420.0, 320.0];
        let paper = [280.0, 210.0];
        let anchor = [210.0, 160.0];
        assert_eq!(view.placement(area, paper).origin, [0.0, 2.5]);
        view.zoom(area, paper, anchor, 3);
        assert_eq!(view.percent(), 200);
        assert_eq!(view.placement(area, paper).origin, [-210.0, -155.0]);
        view.scroll(area, paper, [10000.0, 10000.0]);
        assert_eq!(view.placement(area, paper).origin, [-420.0, -310.0]);
        view.zoom(area, paper, anchor, -20);
        assert_eq!(view.placement(area, paper).origin, [0.0, 2.5]);
    }
}
