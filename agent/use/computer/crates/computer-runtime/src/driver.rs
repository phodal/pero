use computer_core::{Window, WindowBounds, WindowImage};
use pero_contracts::{computer_runtime::*, computer_use::*};

/// A platform retains its own snapshot; the shared session never interprets it.
pub struct WindowObservation<S> {
    pub source: S,
    pub bounds: Option<WindowBounds>,
    pub elements: Vec<ComputerElement>,
    pub image: Result<WindowImage, ComputerCaptureStatus>,
    pub truncated: bool,
}

/// Port owned by the runtime consumer, implemented by the three native libraries.
pub trait DesktopDriver {
    type Snapshot;
    fn pick_surface(&self, _snapshot: &Self::Snapshot) -> Option<PickSurface> {
        None
    }
    fn annotate(
        &self,
        _snapshot: &Self::Snapshot,
        _elements: &[ComputerElement],
        _bytes: &[u8],
    ) -> Result<Vec<u8>, ComputerError> {
        Err(crate::error(ComputerErrorCode::Unsupported, "Numbered screenshots require macOS"))
    }
    fn environment(&self) -> ComputerEnvironment;
    fn observations(&self) -> Vec<ComputerObservationKind>;
    fn actions(&self) -> Vec<ComputerActionSupport>;
    fn status(&self) -> ComputerDriverStatus;
    fn targets(&self) -> Result<Vec<Window>, ComputerError>;
    fn inspect_pick(&self, _point: [f64; 2]) -> Result<Option<PickHit>, ComputerError> {
        Err(crate::error(ComputerErrorCode::Unsupported, "Screen selection requires macOS"))
    }
    fn focused_window(&self, _pid: i32) -> Result<Window, ComputerError> {
        Err(crate::error(
            ComputerErrorCode::Unsupported,
            "Appshot requires macOS",
        ))
    }
    fn open(
        &self,
        application: &ComputerApplicationSelector,
    ) -> Result<(Option<Window>, String), ComputerError>;
    fn bounds(&self, window: &Window) -> Option<WindowBounds>;
    fn observe(
        &self,
        window: &Window,
        options: &ComputerObserveOptions,
        basis: Option<&Self::Snapshot>,
    ) -> Result<WindowObservation<Self::Snapshot>, ComputerError>;
    fn text_recognizer(&self) -> Option<crate::TextRecognizer> {
        None
    }
    /// Platform-specific refusals that are certain before any native input,
    /// such as parameters the adapter cannot express. Rejected, never unknown.
    fn admit(
        &self,
        _snapshot: &Self::Snapshot,
        _action: &ComputerAction,
    ) -> Result<(), ComputerError> {
        Ok(())
    }
    fn input(
        &self,
        window: &Window,
        snapshot: &Self::Snapshot,
        action: ComputerAction,
        cancellation: &crate::Cancellation,
    ) -> Result<Option<ComputerExecution>, ComputerError>;
}
