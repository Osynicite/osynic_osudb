use osynic_osudb::entity::osu::field::modification::ModSet;
use osynic_osudb::io::bit::Bit;
use osynic_osudb::io::read::{action, actions, number};
use osynic_osudb::prelude::*;

#[test]
fn bit_helpers_read_and_write_selected_bits() {
    let mut value = 0b0001_0000_u8;
    assert!(value.test_bit(4));
    assert!(!value.test_bit(7));

    value.assign_bit(7, true);
    value.assign_bit(4, false);
    assert_eq!(value, 0b1000_0000);
    assert!(!value.test_bit(4));
    assert!(value.test_bit(7));
}

#[test]
fn mod_set_builds_without_mutating_the_original() {
    let base = ModSet::empty();
    let mods = base.with(Mod::Hidden).with(Mod::DoubleTime);

    assert_eq!(base.bits(), 0);
    assert_eq!(mods.bits(), (1 << 3) | (1 << 6));
    assert!(mods.contains(Mod::Hidden));
    assert!(mods.contains(Mod::DoubleTime));
    assert!(!mods.contains(Mod::HardRock));

    let without_hidden = mods.without(Mod::Hidden);
    assert!(mods.contains(Mod::Hidden));
    assert!(!without_hidden.contains(Mod::Hidden));
    assert_eq!(without_hidden.bits(), 1 << 6);
}

#[test]
fn button_sets_press_and_release_independent_bits() {
    let pressed = StandardButtonSet::none()
        .press(StandardButton::MousePrimary)
        .press(StandardButton::KeySecondary);
    assert!(pressed.is_down(StandardButton::MousePrimary));
    assert!(pressed.is_down(StandardButton::KeySecondary));
    assert!(!pressed.is_down(StandardButton::MouseSecondary));

    let released = pressed.release(StandardButton::MousePrimary);
    assert!(!released.is_down(StandardButton::MousePrimary));
    assert!(released.is_down(StandardButton::KeySecondary));
    assert!(pressed.is_down(StandardButton::MousePrimary));

    let mania = ManiaButtonSet::none().press(0).press(31);
    assert_eq!(mania.bits(), (1 << 31) | 1);
    assert!(mania.is_down(31));
    assert!(!mania.release(31).is_down(31));
}

#[test]
fn parses_signed_and_fractional_replay_actions() {
    let input = b"0|1|2|3,-10|-12.5|0.25|5.0,";
    let (remaining, parsed) = actions(input).expect("valid replay action stream");
    assert!(remaining.is_empty());
    assert_eq!(
        parsed,
        vec![
            Action {
                delta: 0,
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            Action {
                delta: -10,
                x: -12.5,
                y: 0.25,
                z: 5.0,
            },
        ]
    );
}

#[test]
fn rejects_malformed_or_truncated_actions() {
    assert!(action(b"1|2|3|0").is_err());
    assert!(action(b"1|2|x|0,").is_err());
    assert!(action(b"1|2|3|").is_err());
    assert!(number(b"").is_err());
    assert!(number(b"-").is_err());
}
