//! Builds the two X100VI SD start-up files with 65:24 from a person's own firmware 1.31 update.
//! The interface is plain C so that a page can call it without generated glue.
mod badges;
mod words;

use std::collections::BTreeMap;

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

/// The PERFORMANCE mode the card starts in. `Camera` leaves the camera's own setting alone.
#[derive(Clone, Copy, PartialEq)]
pub enum Performance {
    Camera,
    Normal,
    Economy,
    Boost,
}

#[derive(Clone, Copy)]
pub struct Choices {
    /// Ignore AUTO POWER OFF.
    pub stay_awake: bool,
    pub performance: Performance,
}

/// The files on the card. The update file itself is never one of them.
const NAMES: [&str; 2] = ["ffboot.bin", "marble_init.bin"];

/// Checksums of the files the project's own build made, in the order of `NAMES`:
/// first by `stay_awake` (off, on), then by `Performance`.
const EXPECTED: [[[&str; 2]; 4]; 2] = [
    [
        [
            "4420aff0bb19e7a179ec4008aa3a39f8e1c6709adc743b2b9446c48d6e816225",
            "54ed8dbf7fd8a7c0e58584af9f657966c056d89d40dd3871ef211278d9f09f7b",
        ],
        [
            "a3a07403170f2e74d2141d769a8c08d99cb2d35094e48d04854425f9d41bd876",
            "48217d59a1fe1c87c71e62987a20d9b1c92e3ec3474da6a8effe1ce5405ca031",
        ],
        [
            "53ca96f780b8c418bdf22ce460d219a8ad66fb021cae5d9b93bda2c205e9bf02",
            "aacacb1ba3057764bbda73e817af7ac62227234fd0ac3d2502ca9bb793fe9e35",
        ],
        [
            "b73a972a4a30edc28c4a39067c6b4ddf4b6d385a12830df7a53b9820a7529006",
            "36c8b6ff0dcde104926090f883ca66443fa4a29b88067ec71889642683269fb3",
        ],
    ],
    [
        [
            "f6d7baf1367a55bbb933bdd49277aa2b873d340666f0b0a1eb6d724c7df64daa",
            "72c472e6b3c16236f34f0ef06091dbdedfaf1f8a3f56145c788c698507d3f270",
        ],
        [
            "f1584c42257a7066c09f3732ca23445e3d842eeb78b790a526a6944f1eb5f224",
            "b460aa8bedd75e7f87af7dd11cb4f82d3ee870ad68c337e79536dda8e5369fca",
        ],
        [
            "aa3a82bdc42c43a8e8b1d86e38c93f828c0c87b0c34374cfa9a481a0a1e1fc50",
            "3a3d68092fba5fa9534c70a74d9e455855acf5b46e24bdd1bd041c7759c30102",
        ],
        [
            "55d7e1c53ef7e6e9469e277dd781ab80d2632f75a4fb60a3c5b72be92eace5fe",
            "b51a059ad762b94453cb2e54f68d7f849f4d26247618b67f83318bbd20d190e2",
        ],
    ],
];

/// The replaced words for these choices, with their new values.
fn words(choices: Choices) -> BTreeMap<usize, u32> {
    let mut words: BTreeMap<usize, u32> = words::WORDS.iter().copied().collect();
    if !choices.stay_awake {
        words.remove(&words::STAY_AWAKE);
    }
    let mode = match choices.performance {
        Performance::Camera => return words,
        Performance::Normal => 0,
        Performance::Economy => 1,
        Performance::Boost => 2,
    };
    words.extend(words::PERFORMANCE.iter().copied());
    *words.get_mut(&words::PERFORMANCE_MODE).unwrap() |= mode << 5;
    words
}

/// The files in the order of `NAMES`.
pub fn card(source: &[u8], choices: Choices) -> Result<Vec<Vec<u8>>, String> {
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
        let edits = words(choices)
            .into_iter()
            .map(|(address, new)| Edit {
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
    files.retain(|f| NAMES.iter().any(|name| f.name.eq_ignore_ascii_case(name)));
    unsafe { progress(4) };
    apply_speed_options(&mut files, SpeedOptions { lz4: true, high_speed: true, sdma: true })
        .map_err(text)?;
    unsafe { progress(5) };
    let expected = EXPECTED[choices.stay_awake as usize][choices.performance as usize];
    NAMES
        .iter()
        .zip(expected)
        .map(|(name, sha256)| {
            let at = files
                .iter()
                .position(|f| f.name.eq_ignore_ascii_case(name))
                .ok_or_else(|| format!("{name} was not built"))?;
            let bytes = files.swap_remove(at).bytes;
            let made = fujimod_firmware::sha256(&bytes);
            if made != sha256 {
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
/// with the reason as part 0. `performance` counts as `Performance` does.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn build(at: *mut u8, size: usize, stay_awake: u32, performance: u32) -> u32 {
    let source = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, size)) };
    let performance = match performance {
        1 => Performance::Normal,
        2 => Performance::Economy,
        3 => Performance::Boost,
        _ => Performance::Camera,
    };
    let choices = Choices { stay_awake: stay_awake != 0, performance };
    let (made, parts) = match card(&source, choices) {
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
