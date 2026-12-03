use app_core::once::{AskOnce, Want};

fn ticket(want: Want) -> u64 {
    match want {
        Want::Ask(ticket) => ticket,
        other => panic!("expected to be told to ask, got {other:?}"),
    }
}

#[test]
fn a_new_key_must_be_asked_about_and_holds_nothing_yet() {
    let mut once: AskOnce<String, Vec<u8>> = AskOnce::new();
    assert!(matches!(once.want(Some("a".into())), Want::Ask(_)));
    assert!(once.waiting());
    assert!(once.value().is_empty());
    assert_eq!(once.key(), Some(&"a".to_string()));
}

#[test]
fn the_same_key_is_asked_about_only_once() {
    let mut once: AskOnce<String, Vec<u8>> = AskOnce::new();
    let first = ticket(once.want(Some("a".into())));
    assert_eq!(once.want(Some("a".into())), Want::Same);
    assert!(once.answer(first, vec![1, 2]));
    assert_eq!(once.want(Some("a".into())), Want::Same);
    assert_eq!(once.value(), &vec![1, 2]);
    assert!(!once.waiting());
}

#[test]
fn an_answer_for_an_earlier_key_is_dropped() {
    let mut once: AskOnce<String, Vec<u8>> = AskOnce::new();
    let first = ticket(once.want(Some("a".into())));
    let second = ticket(once.want(Some("b".into())));
    assert!(!once.still_wanted(first));
    assert!(!once.answer(first, vec![9]));
    assert!(once.value().is_empty());
    assert!(once.answer(second, vec![1]));
    assert!(!once.answer(second, vec![2]));
    assert_eq!(once.value(), &vec![1]);
}

#[test]
fn another_key_takes_the_old_value_away_at_once() {
    let mut once: AskOnce<String, Vec<u8>> = AskOnce::new();
    let first = ticket(once.want(Some("a".into())));
    once.answer(first, vec![1]);
    assert!(matches!(once.want(Some("b".into())), Want::Ask(_)));
    assert!(once.value().is_empty());
}

#[test]
fn no_key_clears_and_asks_nothing() {
    let mut once: AskOnce<String, Vec<u8>> = AskOnce::new();
    assert_eq!(once.want(None), Want::Same);
    let first = ticket(once.want(Some("a".into())));
    assert_eq!(once.want(None), Want::Cleared);
    assert!(!once.answer(first, vec![1]));
    assert!(once.value().is_empty());
    assert!(!once.waiting());
    assert_eq!(once.key(), None);
}
