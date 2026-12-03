use app_core::media::Command;

#[test]
fn the_plain_commands_are_known_by_name() {
    assert_eq!(Command::named("play", None), Some(Command::Play));
    assert_eq!(Command::named("pause", None), Some(Command::Pause));
    assert_eq!(Command::named("toggle", None), Some(Command::Toggle));
    assert_eq!(Command::named("next", None), Some(Command::Next));
    assert_eq!(Command::named("previous", None), Some(Command::Previous));
}

#[test]
fn a_jump_needs_somewhere_to_jump_to() {
    assert_eq!(Command::named("seek", Some(42_000)), Some(Command::Seek(42_000)));
    assert_eq!(Command::named("seek", None), None);
}

#[test]
fn anything_else_is_not_a_command() {
    assert_eq!(Command::named("", None), None);
    assert_eq!(Command::named("stop", None), None);
    assert_eq!(Command::named("PLAY", None), None);
    assert_eq!(Command::named("play ", Some(1)), None);
}
