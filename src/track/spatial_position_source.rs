use crate::synthesis::SpatialPosition;

#[derive(Debug, Default, Copy, Clone)]
pub struct TweenState {
    pub start_time: Option<f32>,
    pub duration: f32,
    pub sample_clock: f32,
    pub elapsed_time: f32,
}

impl TweenState {
    pub fn elapsed(&self) -> Option<f32> {
        self.start_time.map(|t| self.elapsed_time - t)
    }

    pub fn finished(&self) -> bool {
        self.elapsed().map(|t| t >= self.duration).unwrap_or(true)
    }

    pub fn progress(&self) -> f32 {
        self.elapsed()
            .map(|t| (t / self.duration).clamp(0.0, 1.0))
            .unwrap_or(1.0)
    }
}

#[derive(Default)]
pub enum SpatialPositionSource {
    /// No position at all
    #[default]
    None,
    /// A static position.
    Static(SpatialPosition),
    /// A static fn-based spatial position source.
    Fn(fn(TweenState) -> Option<SpatialPosition>),
    /// A heap-allocated, closure-based spatial position source.
    Dyn(Box<dyn Fn(TweenState) -> Option<SpatialPosition> + Send>),
}

impl std::fmt::Debug for SpatialPositionSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::None => write!(f, "None"),
            Self::Static(arg0) => f.debug_tuple("Static").field(arg0).finish(),
            Self::Fn(arg0) => f.debug_tuple("Fn").field(arg0).finish(),
            Self::Dyn(_) => f.debug_tuple("Dyn Fn").finish(),
        }
    }
}

#[allow(unused)]
impl SpatialPositionSource {
    pub(crate) fn spatial_position(&self, tween_state: TweenState) -> Option<SpatialPosition> {
        match self {
            SpatialPositionSource::None => None,
            SpatialPositionSource::Static(spatial_position) => Some(*spatial_position),
            SpatialPositionSource::Fn(f) => f(tween_state),
            SpatialPositionSource::Dyn(f) => f(tween_state),
        }
    }

    pub(crate) fn is_some(&self) -> bool {
        if let Self::None = self {
            return true;
        }
        false
    }
}
