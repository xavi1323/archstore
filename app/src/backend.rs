use std::pin::Pin;

use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, status)]
        type ArchStoreBackend = super::ArchStoreBackendRust;

        #[qinvokable]
        #[cxx_name = "submitSearch"]
        fn submit_search(self: Pin<&mut Self>, query: &QString);
    }
}

#[derive(Default)]
pub struct ArchStoreBackendRust {
    status: QString,
}

impl qobject::ArchStoreBackend {
    pub fn submit_search(self: Pin<&mut Self>, query: &QString) {
        let query = query.to_string();
        let status = if query.trim().is_empty() {
            "Enter an application name to search.".to_owned()
        } else {
            format!(
                "Search interface ready for “{}”. Source adapter wiring is in progress.",
                query.trim()
            )
        };
        self.set_status(QString::from(status));
    }
}
