//! The window (`cpp/window.h`).

use cxx::UniquePtr;
use cxx_qt::Threading;
use hearth_controller::Heard;

use crate::bridge::desk::{self, ffi::Desk};
use crate::table::Table;

#[cxx::bridge(namespace = "hearth::boxes")]
mod ffi {
    // SAFETY: declared with the header that defines them; `installTranslation`
    // gives the application a translator, whose data lasts as long as the
    // program.
    unsafe extern "C++" {
        include!("hearth-boxes/window.h");
        type Desk = crate::bridge::desk::ffi::Desk;
        type Window;

        /// The desk must outlive the window.
        #[rust_name = "new_window"]
        unsafe fn newWindow(desk: Pin<&mut Desk>) -> UniquePtr<Window>;
        /// Whether the view is loaded, and shown.
        fn open(self: Pin<&mut Window>) -> bool;
        /// Those that the system prefers, the first the best, as BCP 47 writes
        /// them.
        fn languages() -> Vec<String>;
        #[rust_name = "install_translation"]
        fn installTranslation(translation: &'static [u8]);
    }
}

pub use ffi::{install_translation, languages};

/// The view does not load.
#[derive(Debug, thiserror::Error)]
#[error("the view cannot be loaded")]
pub struct Error;

/// The window over the whole screen, and what it shows, which outlives it: the
/// fields are dropped in order.
pub struct Window {
    _window: UniquePtr<ffi::Window>,
    desk: UniquePtr<Desk>,
}

impl Window {
    pub fn open(table: Table) -> Result<Self, Error> {
        let mut desk = desk::new(table);
        // SAFETY: `Self` drops the desk after the window; on an error, the
        // window, declared last, is dropped first.
        let mut window = unsafe { ffi::new_window(desk.as_mut().ok_or(Error)?) };
        desk.as_mut().ok_or(Error)?.start();
        if !window.as_mut().is_some_and(|window| window.open()) {
            return Err(Error);
        }
        Ok(Self {
            _window: window,
            desk,
        })
    }

    /// Takes what is heard from the controllers, from any thread; false once
    /// the window has closed.
    pub fn listener(&self) -> Option<Box<dyn Fn(Heard) -> bool + Send + Sync>> {
        let desk = self.desk.as_ref()?.qt_thread();
        Some(Box::new(move |heard| {
            desk.queue(move |desk| desk.hear(heard)).is_ok()
        }))
    }
}
