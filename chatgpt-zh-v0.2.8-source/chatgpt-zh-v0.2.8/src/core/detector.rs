use std::cmp::Ordering;
use std::path::Path;

use crate::adapters::adapter;
use crate::model::{ClientInfo, ClientKind, InstallKind, PersistedState, RawInstall};
use crate::platform::{process, windows};
use crate::util::path_starts_with_ignore_case;

use super::history;

fn version_key(version: &str) -> Vec<u64> {
    version
        .split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<u64>().ok())
        .collect()
}

fn compare_candidates(
    a: &&RawInstall,
    b: &&RawInstall,
    processes: &[process::ProcessInfo],
) -> Ordering {
    let running = |raw: &RawInstall| {
        let root = raw.app_dir.to_string_lossy();
        processes.iter().any(|p| {
            p.image_path
                .as_ref()
                .is_some_and(|path| path_starts_with_ignore_case(&path.to_string_lossy(), &root))
        })
    };
    running(a)
        .cmp(&running(b))
        .then_with(|| {
            let a_msix = a.install_kind == InstallKind::Msix;
            let b_msix = b.install_kind == InstallKind::Msix;
            a_msix.cmp(&b_msix)
        })
        .then_with(|| version_key(&a.version).cmp(&version_key(&b.version)))
}

/// Read-only detection. It never launches, stops, or writes to a client.
pub fn detect_all(data_root: &Path) -> (PersistedState, Vec<ClientInfo>) {
    let state = history::load(data_root);
    let processes = process::list();
    let installs = windows::all_installs();
    let mut clients = Vec::new();
    for kind in ClientKind::ALL {
        let selected = installs
            .iter()
            .filter(|raw| raw.kind == kind)
            .max_by(|a, b| compare_candidates(a, b, &processes));
        clients.push(adapter(kind).assess(selected, &processes, &state));
    }
    (state, clients)
}
