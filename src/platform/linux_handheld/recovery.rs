//! Exit the local session to the text login prompt.
use crate::{
    app::{AppEntry, AppManifest},
    discovery::Catalog,
};
use std::path::Path;

pub fn integrate(catalog: &mut Catalog, home: &Path) {
    if super::super::wayland_session() && home.join(".local/share/vitrallis/launch").is_file() {
        let launcher = home.join(".local/share/vitrallis/launch");
        catalog.apps.retain(|app| app.manifest.entry != launcher);
        catalog.apps.push(AppEntry {
            source: crate::app::AppSource::System,
            id: "vitrallis-exit-session".into(),
            name: "Exit Vitrallis".into(),
            icon: None,
            manifest: AppManifest {
                entry: launcher,
                args: vec!["stop".into()],
                ..AppManifest::default()
            },
            unavailable: None,
        });
    }
}
