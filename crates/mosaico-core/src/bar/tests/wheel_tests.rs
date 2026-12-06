use super::*;

/// The steps each of `notches` completes, turned one after another.
fn steps(notches: &[f32]) -> Vec<i32> {
    let mut wheel = WheelSteps::default();
    notches.iter().map(|&turn| wheel.turn(turn)).collect()
}

#[test]
fn each_notch_is_a_step_as_it_is_turned() {
    // Act
    let steps = steps(&[1.0, 1.0, -1.0]);

    // Assert
    assert_eq!(steps, [1, 1, -1]);
}

#[test]
fn a_turn_of_several_notches_is_as_many_steps() {
    // Act
    let steps = steps(&[3.0]);

    // Assert
    assert_eq!(steps, [3]);
}

#[test]
fn fractions_of_a_notch_add_up_to_one() {
    // Act -- tenths do not add up to one exactly.
    let steps = steps(&[0.1; 10]);

    // Assert
    assert_eq!(steps.iter().sum::<i32>(), 1);
    assert_eq!(steps.last(), Some(&1));
}

#[test]
fn a_slow_high_resolution_wheel_steps_once_its_eighths_make_a_notch() {
    // Act
    let steps = steps(&[0.125; 9]);

    // Assert
    assert_eq!(steps, [0, 0, 0, 0, 0, 0, 0, 1, 0]);
}

#[test]
fn the_fraction_left_over_is_dropped_when_the_wheel_turns_the_other_way() {
    // Act -- 0.6 down, then 0.6 up, then 0.5 up.
    let steps = steps(&[0.6, -0.6, -0.5]);

    // Assert -- the 0.6 down takes nothing off the way up.
    assert_eq!(steps, [0, 0, -1]);
}

#[test]
fn a_turn_that_is_not_a_number_is_left_out() {
    // Act
    let steps = steps(&[0.5, f32::NAN, f32::INFINITY, 0.5]);

    // Assert
    assert_eq!(steps, [0, 0, 0, 1]);
}

#[test]
fn clearing_forgets_the_fraction_left_over() {
    // Arrange
    let mut wheel = WheelSteps::default();
    wheel.turn(0.6);

    // Act
    wheel.clear();
    let step = wheel.turn(0.6);

    // Assert
    assert_eq!(step, 0);
}

#[test]
fn fractions_smaller_than_the_slack_still_add_up() {
    // Act -- two thousand turns of a two-thousandth of a notch.
    let steps = steps(&[0.0005; 2000]);

    // Assert
    assert_eq!(steps.iter().sum::<i32>(), 1);
}
