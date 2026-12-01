use proptest::prelude::*;

use super::*;

fn is_a_version_4_uuid(text: &str) -> bool {
    let groups: Vec<&str> = text.split('-').collect();
    let lengths: Vec<usize> = groups.iter().map(|group| group.len()).collect();
    lengths == [8, 4, 4, 4, 12]
        && text
            .bytes()
            .all(|byte| byte == b'-' || matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        && groups[2].starts_with('4')
        && groups[3].starts_with(['8', '9', 'a', 'b'])
}

#[test]
fn writes_its_bits_as_a_version_4_uuid() {
    assert_eq!(
        PromptId::from_bits(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef).as_str(),
        "01234567-89ab-4def-8123-456789abcdef"
    );
}

#[test]
fn forces_the_version_and_variant_bits_whatever_it_is_given() {
    assert_eq!(
        PromptId::from_bits(0).as_str(),
        "00000000-0000-4000-8000-000000000000"
    );
    assert_eq!(
        PromptId::from_bits(u128::MAX).as_str(),
        "ffffffff-ffff-4fff-bfff-ffffffffffff"
    );
}

#[test]
fn draws_a_new_uuid_each_time() {
    let first = PromptId::fresh();
    let second = PromptId::fresh();

    assert!(is_a_version_4_uuid(first.as_str()), "{first:?}");
    assert!(is_a_version_4_uuid(second.as_str()), "{second:?}");
    assert_ne!(first, second);
}

#[test]
fn draws_both_halves_of_its_bits() {
    let first = PromptId::fresh();
    let second = PromptId::fresh();

    assert_ne!(first.as_str()[..18], second.as_str()[..18]);
    assert_ne!(first.as_str()[19..], second.as_str()[19..]);
}

#[test]
fn goes_into_json_as_a_plain_string() {
    let id = PromptId::from_bits(0);

    assert_eq!(
        serde_json::to_string(&id).unwrap(),
        r#""00000000-0000-4000-8000-000000000000""#
    );
}

proptest! {
    #[test]
    fn any_bits_make_a_version_4_uuid(bits in any::<u128>()) {
        prop_assert!(is_a_version_4_uuid(PromptId::from_bits(bits).as_str()));
    }
}
