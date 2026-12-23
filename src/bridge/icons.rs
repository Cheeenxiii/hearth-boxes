//! The `BoxIcons` QML singleton, which serves `crate::icons`.

#[cxx_qt::bridge(namespace = "hearth::boxes")]
pub mod ffi {
    // SAFETY: a type from cxx-qt-lib, declared with the header that defines
    // it.
    #[namespace = ""]
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        type BoxIcons = super::BoxIconsRust;

        /// The path data of an icon that `Icons` does not have.
        #[qinvokable]
        fn path(self: &BoxIcons, name: &QString) -> QString;
    }
}

use cxx_qt_lib::QString;

use crate::icons;

#[derive(Default)]
pub struct BoxIconsRust;

impl ffi::BoxIcons {
    pub fn path(&self, name: &QString) -> QString {
        icons::path(&name.to_string()).into()
    }
}
