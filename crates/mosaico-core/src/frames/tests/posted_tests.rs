//! Whether the window has been seen to move since something was posted
//! to it, and whether the last frame holds the next one back.

use super::*;

/// Where the window was when its frame was posted.
const FROM: Rect = Rect {
    x: 100,
    y: 100,
    width: 640,
    height: 480,
};

/// A frame posted at `when` to a window at `FROM`, seen at `at` since.
fn posted(when: Instant, at: Rect) -> LastPost {
    let mut last = LastPost::new(when, FROM);
    last.seen_at(at);
    last
}

#[test]
fn a_frame_holds_the_next_one_back_while_the_window_has_not_moved() {
    // Arrange
    let now = Instant::now();
    let last = posted(now, FROM);

    // Act / Assert -- however long ago it was posted.
    assert!(last.holds_back());
}

#[test]
fn a_move_seen_since_the_frame_was_posted_does_not_let_the_next_one_go() {
    // Arrange -- the application kept the window wider than the frame
    // asked, as it does for a minimum size, so it never reaches it.
    let now = Instant::now();
    let last = posted(now, Rect { width: 600, ..FROM });

    // Act / Assert -- the frame may still be queued behind the move.
    assert!(last.holds_back());
    assert!(!last.unmoved());
}

#[test]
fn a_report_since_the_frame_was_posted_lets_the_next_one_go() {
    // Arrange -- the window took it without moving.
    let mut last = posted(Instant::now(), FROM);

    // Act
    last.reported();

    // Assert -- though it has not been seen to move.
    assert!(!last.holds_back());
    assert!(last.unmoved());
}

#[test]
fn a_move_seen_once_counts_even_back_where_it_was() {
    // Arrange -- the frame landed and the window was seen there.
    let now = Instant::now();
    let mut last = posted(now, Rect { x: 120, ..FROM });

    // Act -- then the window was sent back.
    last.seen_at(FROM);

    // Assert
    assert!(!last.unmoved());
}
