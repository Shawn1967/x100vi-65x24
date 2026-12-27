//! Builds the two X100VI SD start-up files with 65:24 from a person's own firmware 1.31 update.
//! The interface is plain C so that a page can call it without generated glue.
mod badges;
mod words;

use fujimod_recovery::image::{Edit, Overlay, OverlayRegion, transform};
use fujimod_recovery::{Recipe, SpeedOptions, StartupOptions, apply_speed_options, use_speed_loader};

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn progress(step: u32);
}
#[cfg(not(target_family = "wasm"))]
unsafe fn progress(step: u32) {
    eprintln!("step {step}");
}

/// Checksums of the files the project's own build made.
const EXPECTED: [(&str, &str); 2] = [
    ("ffboot.bin", "f6d7baf1367a55bbb933bdd49277aa2b873d340666f0b0a1eb6d724c7df64daa"),
    ("marble_init.bin", "72c472e6b3c16236f34f0ef06091dbdedfaf1f8a3f56145c788c698507d3f270"),
];

/// The files in the order of `EXPECTED`. The update file itself is never part of the result.
pub fn card(source: &[u8]) -> Result<Vec<Vec<u8>>, String> {
    let text = |e: fujimod_recovery::image::Error| e.to_string();
    let recipe = Recipe::bundled("x100vi-131")
        .map_err(text)?
        .ok_or("Missing X100VI 1.31 recipe")?;
    if source.len() != recipe.source_size || fujimod_firmware::sha256(source) != recipe.source_sha256 {
        return Err("wrong-file".into());
    }
    unsafe { progress(1) };
    let plan = recipe.plan.as_ref().ok_or("Missing RAM plan")?;
    let (icons, menu, edits) = {
        let image = transform(&fujimod_firmware::invert(source), plan).map_err(text)?;
        unsafe { progress(2) };
        let (icons, menu) = badges::build(&image)?;
        let edits = words::WORDS
            .iter()
            .map(|&(address, new)| Edit {
                address,
                old: u32::from_le_bytes(image[address..address + 4].try_into().unwrap()),
                new,
                what: "65:24".into(),
            })
            .collect();
        (icons, menu, edits)
    };
    let region = |name: &str, address, bytes| OverlayRegion { name: name.into(), address, bytes };
    let overlay = Overlay {
        regions: vec![
            region("menu-lists", badges::MENU_AT, menu),
            region("icons", badges::ICONS_AT, icons),
        ],
        edits,
    };
    unsafe { progress(3) };
    use_speed_loader(true);
    let mut files = recipe
        .build_startup_with_overlay(source, StartupOptions::default(), &overlay)
        .map_err(text)?;
    // The update file is never written to the card.
    files.retain(|f| EXPECTED.iter().any(|(name, _)| f.name.eq_ignore_ascii_case(name)));
    unsafe { progress(4) };
    apply_speed_options(&mut files, SpeedOptions { lz4: true, high_speed: true, sdma: true })
        .map_err(text)?;
    unsafe { progress(5) };
    EXPECTED
        .iter()
        .map(|(name, sha256)| {
            let at = files
                .iter()
                .position(|f| f.name.eq_ignore_ascii_case(name))
                .ok_or_else(|| format!("{name} was not built"))?;
            let bytes = files.swap_remove(at).bytes;
            let made = fujimod_firmware::sha256(&bytes);
            if made != *sha256 {
                return Err(format!("{name} came out different from the tested one ({made})"));
            }
            Ok(bytes)
        })
        .collect()
}

static mut RESULT: Vec<Vec<u8>> = Vec::new();

#[unsafe(no_mangle)]
pub extern "C" fn reserve(size: usize) -> *mut u8 {
    Box::leak(vec![0u8; size].into_boxed_slice()).as_mut_ptr()
}
/// Builds from the bytes at `at`, taking them back. 1 when both files were made; 0 when not,
/// with the reason as part 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn build(at: *mut u8, size: usize) -> u32 {
    let source = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, size)) };
    let (made, parts) = match card(&source) {
        Ok(files) => (1, files),
        Err(reason) => (0, vec![reason.into_bytes()]),
    };
    unsafe { RESULT = parts };
    made
}
#[unsafe(no_mangle)]
pub extern "C" fn part_at(n: usize) -> *const u8 {
    unsafe { (&*&raw const RESULT)[n].as_ptr() }
}
#[unsafe(no_mangle)]
pub extern "C" fn part_size(n: usize) -> usize {
    unsafe { (&*&raw const RESULT)[n].len() }
}
