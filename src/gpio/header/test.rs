use super::*;

fn count(wanted: HeaderPin) -> usize {
    HEADER_PINS.iter().filter(|pin| **pin == wanted).count()
}

#[test]
fn header_has_every_gpio_number_once() {
    for number in 0..=27 {
        assert_eq!(count(Gpio(number)), 1, "GPIO {number}");
    }
    assert_eq!(count(Power3V3), 2);
    assert_eq!(count(Power5V), 2);
    assert_eq!(count(Ground), 8);
}

#[test]
fn physical_numbers_match_the_real_board() {
    assert_eq!(physical_number(2), Some(3));
    assert_eq!(physical_number(17), Some(11));
    assert_eq!(physical_number(21), Some(40));
    assert_eq!(physical_number(40), None);
}
