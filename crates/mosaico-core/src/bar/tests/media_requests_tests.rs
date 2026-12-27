//! One request at most outstanding for each session, whatever the order
//! of the changes and the answers (#317).

use super::MediaChange;

use super::tests::{asked, currents, listing, reply, session, text, titles};
use super::{MediaAsked, MediaRead, MediaTicket};

#[test]
fn a_slow_sessions_answer_counts_after_other_sessions_caused_several_reads() {
    // Arrange
    let mut read = MediaRead::default();
    let first = read.list(
        vec![listing(1, "slow"), listing(2, "fast")],
        None,
        MediaChange::Sessions,
    );
    reply(&mut read, &first, session(2), "Fast", "F");
    for n in 0..3 {
        let again = read.list(
            vec![listing(1, "slow"), listing(2, "fast")],
            None,
            MediaChange::Session,
        );
        reply(&mut read, &again, session(2), &format!("Fast {n}"), "F");
    }

    // Act
    let taken = reply(&mut read, &first, session(1), "Slow", "S");

    // Assert
    assert!(taken);
    assert_eq!(titles(&read), ["Slow", "Fast 2"]);
}

#[test]
fn a_session_with_a_request_outstanding_is_not_asked_again_by_a_read() {
    // Arrange
    let mut read = MediaRead::default();
    let first = read.list(
        vec![listing(1, "slow"), listing(2, "fast")],
        None,
        MediaChange::Sessions,
    );
    reply(&mut read, &first, session(2), "Fast", "F");

    // Act
    let again = read.list(
        vec![listing(1, "slow"), listing(2, "fast")],
        None,
        MediaChange::Session,
    );

    // Assert
    assert_eq!(asked(&again), [session(2)]);
}

#[test]
fn a_session_that_changed_while_asked_is_due_once_it_answers() {
    // Arrange
    let mut read = MediaRead::default();
    let first = read.list(vec![listing(1, "slow")], None, MediaChange::Sessions);
    read.list(vec![listing(1, "slow")], None, MediaChange::Session);
    assert!(read.due().is_empty());

    // Act
    reply(&mut read, &first, session(1), "Old", "S");
    let due = read.due();

    // Assert
    assert_eq!(asked(&due), [session(1)]);
    assert_eq!(titles(&read), ["Old"]);
    reply(&mut read, &due, session(1), "New", "S");
    assert_eq!(titles(&read), ["New"]);
    assert!(read.due().is_empty());
}

#[test]
fn a_session_with_nothing_outstanding_and_no_change_is_not_due() {
    // Arrange
    let mut read = MediaRead::default();
    let t = read.list(vec![listing(1, "a")], None, MediaChange::Sessions);

    // Act
    reply(&mut read, &t, session(1), "Song", "A");

    // Assert
    assert!(read.due().is_empty());
}

#[test]
fn a_late_answer_for_the_current_session_after_it_changed_is_discarded_and_asked_again() {
    // Arrange
    let mut read = MediaRead::default();
    let listed = || vec![listing(1, "browser"), listing(2, "browser")];
    let first = read.list(listed(), Some("browser".into()), MediaChange::Sessions);
    reply(&mut read, &first, session(1), "Tab one", "A");
    reply(&mut read, &first, session(2), "Tab two", "B");
    let again = read.list(listed(), Some("browser".into()), MediaChange::Current);
    assert!(!asked(&again).contains(&MediaAsked::Current));

    // Act
    let taken = reply(&mut read, &first, MediaAsked::Current, "Tab two", "B");
    let due = read.due();

    // Assert -- what it said is about the current session before
    assert!(taken);
    assert_eq!(currents(&read), [true, false]);
    assert!(asked(&due).contains(&MediaAsked::Current));
    reply(&mut read, &due, MediaAsked::Current, "Tab two", "B");
    assert_eq!(currents(&read), [false, true]);
}

#[test]
fn an_answer_from_before_the_sessions_were_numbered_anew_is_dropped() {
    // Arrange
    let mut read = MediaRead::default();
    let before = read.list(vec![listing(1, "old")], None, MediaChange::Sessions);
    let after = read.list(vec![listing(1, "new")], None, MediaChange::Sessions);

    // Act
    let taken = reply(&mut read, &before, session(1), "Old", "O");

    // Assert
    assert!(!taken);
    assert!(titles(&read).is_empty());
    assert!(reply(&mut read, &after, session(1), "New", "N"));
    assert_eq!(titles(&read), ["New"]);
}

#[test]
fn a_session_that_left_while_asked_is_neither_applied_nor_due() {
    // Arrange
    let mut read = MediaRead::default();
    let first = read.list(
        vec![listing(1, "gone"), listing(2, "stays")],
        None,
        MediaChange::Sessions,
    );
    read.list(vec![listing(2, "stays")], None, MediaChange::Session);

    // Act
    let taken = reply(&mut read, &first, session(1), "Gone", "G");
    reply(&mut read, &first, session(2), "Stays", "S");
    let due = read.due();

    // Assert
    assert!(!taken);
    assert_eq!(titles(&read), ["Stays"]);
    assert_eq!(asked(&due), [session(2)]);
}

/// A step of the interleaving test.
#[derive(Debug, Clone, Copy)]
enum Step {
    Renumber,
    Change,
    Answer(usize),
}

/// Runs `steps`, answering the outstanding request at the index each
/// answer step names, and returns the most requests found outstanding
/// for one thing in one numbering.
fn most_outstanding(steps: &[Step]) -> usize {
    let listed = || vec![listing(1, "a"), listing(2, "b")];
    let current = || Some("a".to_string());
    let mut read = MediaRead::default();
    let mut epoch = 0;
    let mut outstanding: Vec<(u32, MediaTicket)> = Vec::new();
    let tickets = read.list(listed(), current(), MediaChange::Sessions);
    outstanding.extend(tickets.into_iter().map(|t| (epoch, t)));
    let mut most = 0;
    for step in steps {
        let issued = match *step {
            Step::Renumber => {
                epoch += 1;
                read.list(listed(), current(), MediaChange::Sessions)
            }
            Step::Change => read.list(listed(), current(), MediaChange::Session),
            Step::Answer(n) => {
                if outstanding.is_empty() {
                    continue;
                }
                let (_, ticket) = outstanding.remove(n % outstanding.len());
                read.answer(ticket, text("T", "A"));
                read.due()
            }
        };
        outstanding.extend(issued.into_iter().map(|t| (epoch, t)));
        for (e, t) in &outstanding {
            let same = (outstanding.iter())
                .filter(|(other, o)| other == e && o.asked() == t.asked())
                .count();
            most = most.max(same);
        }
    }
    most
}

#[test]
fn never_more_than_one_request_is_outstanding_for_a_session_in_one_numbering() {
    // Arrange
    let steps = [
        Step::Renumber,
        Step::Change,
        Step::Answer(0),
        Step::Answer(1),
    ];
    let mut sequences: Vec<Vec<Step>> = vec![Vec::new()];
    for _ in 0..6 {
        sequences = sequences
            .into_iter()
            .flat_map(|prefix| {
                steps.iter().map(move |step| {
                    let mut next = prefix.clone();
                    next.push(*step);
                    next
                })
            })
            .collect();
    }

    // Act, Assert
    for sequence in &sequences {
        assert_eq!(most_outstanding(sequence), 1, "{sequence:?}");
    }
}
