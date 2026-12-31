use super::*;

fn names(libraries: &[&str]) -> Vec<String> {
    libraries.iter().map(ToString::to_string).collect()
}

/// A 64-bit program image with one section, mapped at `0x1000`, that
/// imports `libraries`.
fn program(libraries: &[&str]) -> Vec<u8> {
    const SECTION_AT: usize = 0x200;
    const MAPPED_AT: u32 = 0x1000;
    let mut section = vec![0; (libraries.len() + 1) * 20];
    for (index, library) in libraries.iter().enumerate() {
        let name = MAPPED_AT + u32::try_from(section.len()).expect("a small image");
        section[index * 20 + 12..index * 20 + 16].copy_from_slice(&name.to_le_bytes());
        section.extend_from_slice(library.as_bytes());
        section.push(0);
    }
    let size = u32::try_from(section.len()).expect("a small image");

    let mut image = vec![0; SECTION_AT];
    image[..2].copy_from_slice(b"MZ");
    image[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
    image[0x80..0x84].copy_from_slice(b"PE\0\0");
    image[0x86..0x88].copy_from_slice(&1u16.to_le_bytes());
    image[0x94..0x96].copy_from_slice(&240u16.to_le_bytes());
    let optional = 0x98;
    image[optional..optional + 2].copy_from_slice(&0x20Bu16.to_le_bytes());
    let imports = optional + 112 + 8;
    image[imports..imports + 4].copy_from_slice(&MAPPED_AT.to_le_bytes());
    let header = optional + 240;
    image[header + 8..header + 12].copy_from_slice(&size.to_le_bytes());
    image[header + 12..header + 16].copy_from_slice(&MAPPED_AT.to_le_bytes());
    image[header + 16..header + 20].copy_from_slice(&size.to_le_bytes());
    image[header + 20..header + 24].copy_from_slice(&0x200u32.to_le_bytes());
    image.extend_from_slice(&section);
    image
}

#[test]
fn the_libraries_a_program_imports_are_read_from_its_file() {
    // Arrange
    let image = program(&["KERNEL32.dll", "VCRUNTIME140.dll"]);

    // Act
    let libraries = imported_libraries(&image);

    // Assert
    assert_eq!(
        libraries,
        Some(names(&["KERNEL32.dll", "VCRUNTIME140.dll"]))
    );
}

#[test]
fn a_program_that_imports_nothing_has_no_libraries() {
    // Arrange
    let image = program(&[]);

    // Act / Assert
    assert_eq!(imported_libraries(&image), Some(Vec::new()));
}

#[test]
fn a_file_that_is_not_a_windows_program_has_no_imports_to_read() {
    // Act / Assert
    assert_eq!(imported_libraries(b"\x7FELF and the rest"), None);
    assert_eq!(imported_libraries(b""), None);
}

#[test]
fn a_program_cut_short_is_not_read() {
    // Arrange
    let mut image = program(&["KERNEL32.dll"]);
    image.truncate(0x200 + 10);

    // Act / Assert
    assert_eq!(imported_libraries(&image), None);
}

#[test]
fn the_c_runtime_does_not_ship_with_windows() {
    // Arrange
    let libraries = names(&["KERNEL32.dll", "VCRUNTIME140.dll", "user32.dll"]);

    // Act / Assert
    assert_eq!(not_shipped(&libraries), names(&["VCRUNTIME140.dll"]));
}

#[test]
fn system_libraries_and_api_sets_ship_with_windows() {
    // Arrange
    let libraries = names(&[
        "kernel32.dll",
        "USER32.DLL",
        "WINHTTP.dll",
        "api-ms-win-core-synch-l1-2-0.dll",
        "api-ms-win-crt-runtime-l1-1-0.dll",
    ]);

    // Act / Assert
    assert_eq!(not_shipped(&libraries), Vec::<String>::new());
}

#[test]
fn a_library_nobody_listed_is_reported() {
    // Act / Assert
    assert_eq!(not_shipped(&names(&["libEGL.dll"])), names(&["libEGL.dll"]));
}

// #344: a program built in this workspace must start on a Windows where
// the Visual C++ runtime was never installed. This test binary is built
// with the workspace's settings, so its own imports show them.
#[cfg(windows)]
#[test]
fn a_program_built_here_imports_only_libraries_that_ship_with_windows() {
    // Arrange
    let this_program = std::env::current_exe().expect("the test binary has a path");
    let bytes = std::fs::read(this_program).expect("the test binary can be read");

    // Act
    let libraries = imported_libraries(&bytes).expect("the test binary is a Windows program");

    // Assert
    assert!(!libraries.is_empty(), "no imports were read");
    assert_eq!(not_shipped(&libraries), Vec::<String>::new());
}
