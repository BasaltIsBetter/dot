use std::borrow::Cow;

use super::*;

fn pixels(width: usize, height: usize, bytes: usize) -> ImageData<'static> {
    ImageData {
        width,
        height,
        bytes: Cow::Owned(vec![0x7f; bytes]),
    }
}

#[test]
fn a_pasted_image_becomes_a_png() {
    let png = encoded(&pixels(2, 3, 24)).unwrap();

    assert!(Image::from_bytes(png).is_ok());
}

#[test]
fn an_image_that_lies_about_its_size_is_left_out() {
    assert_eq!(encoded(&pixels(2, 3, 4)), None);
}

#[test]
fn a_text_is_cut_between_two_characters() {
    assert_eq!(at_most("éàü".to_owned(), 2), "éà");
    assert_eq!(at_most("éàü".to_owned(), 3), "éàü");
    assert_eq!(at_most(String::new(), 3), "");
}

#[test]
fn an_image_too_large_to_keep_is_refused_before_it_is_encoded() {
    let side = 4_097;
    let huge = pixels(side, side, side * side * CHANNELS);

    assert_eq!(png_of(&huge), Some(Err(ImageError::TooLarge)));
    assert!(matches!(png_of(&pixels(2, 3, 24)), Some(Ok(_))));
}

#[test]
fn refuses_an_image_from_one_byte_past_sixty_four_mebibytes_of_pixels() {
    assert_eq!(
        png_of(&pixels(1, 1, LARGEST_PIXELS + 1)),
        Some(Err(ImageError::TooLarge))
    );
    assert_eq!(png_of(&pixels(1, 1, LARGEST_PIXELS)), None);
    let Some(Ok(png)) = png_of(&pixels(2, 3, 24)) else {
        panic!("a small image is encoded");
    };
    assert!(Image::from_bytes(png).is_ok());
}
