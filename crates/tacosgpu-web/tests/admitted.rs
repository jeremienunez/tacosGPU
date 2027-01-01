//! The files that the web module takes are those of the command line, whose own tests hold each
//! figure to its file.
#[path = "../../tacosgpu-cli/src/admitted.rs"]
#[allow(dead_code)]
mod command;

use tacosgpu_web::file::{DENSE, HYBRID};

#[test]
fn the_hybrid_files_are_those_of_the_command_line() {
    assert_eq!(HYBRID.len(), command::ADMITTED.len());
    for (file, known) in HYBRID.iter().zip(&command::ADMITTED) {
        let digest: String = file.digest.iter().map(|byte| format!("{byte:02x}")).collect();
        let figures = (file.name, file.size, file.directory, digest.as_str());
        assert_eq!(figures, (known.name, known.size, known.directory, known.digest));
    }
    // The length alone chooses a file: no two have the same.
    let mut sizes: Vec<u64> = HYBRID.iter().chain([&DENSE]).map(|file| file.size).collect();
    sizes.sort_unstable();
    assert!(sizes.windows(2).all(|pair| pair[0] < pair[1]), "{sizes:?}");
}
