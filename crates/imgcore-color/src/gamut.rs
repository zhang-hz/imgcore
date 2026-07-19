#![allow(clippy::all)]
use crate::ColorIntent;

/// Apply gamut mapping based on the rendering intent.
/// Currently a no-op; actual gamut mapping requires lcms2's intent handling.
pub fn apply_gamut_mapping(_pixel: &mut [f32; 3], _intent: ColorIntent) {
    match _intent {
        ColorIntent::Perceptual => { /* preserve visual relationship */ }
        ColorIntent::RelativeColorimetric => { /* clip to destination gamut */ }
        ColorIntent::Saturation => { /* preserve saturation */ }
        ColorIntent::AbsoluteColorimetric => { /* preserve absolute values */ }
    }
}
