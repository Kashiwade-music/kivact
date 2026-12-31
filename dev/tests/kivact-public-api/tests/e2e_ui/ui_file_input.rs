//! Role: Verify the file input's value, name and native dialog on real windows.
use kivact::prelude::*;
use kivact::ui::file_input;
use kivact_public_api_tests::support::mount;
use std::path::PathBuf;

#[test]
fn a_file_input_writes_the_chosen_path_and_shows_the_name_of_the_file() {
    let (screen, file) = mount(|| {
        let file = signal(None::<PathBuf>);
        (
            file,
            field(
                "Picture",
                file_input(file).filters([("Images", ["png", "jpg"])]),
            ),
        )
    });
    let input = screen.get_by_role(Role::Button, "Picture");
    assert_eq!(input.description(), "No file chosen");
    let path = PathBuf::from("photos").join("cat.png");
    screen.script().push_file_dialog(Some(path.clone()));
    input.click();
    assert_eq!(file.get_untracked(), Some(path));
    assert_eq!(input.description(), "cat.png");
    assert!(input.is_focused(), "the focus comes back from the dialog");
    file.set(None);
    screen.run_until_idle();
    assert_eq!(input.description(), "No file chosen");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_file_input_keeps_its_file_when_the_dialog_is_canceled() {
    let (screen, file) = mount(|| {
        let file = signal(Some(PathBuf::from("old.txt")));
        (file, file_input(file).label("Report"))
    });
    screen.script().push_file_dialog(None);
    screen
        .get_by_role(Role::Button, "Report")
        .press_key(Key::Enter);
    assert_eq!(file.get_untracked(), Some(PathBuf::from("old.txt")));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_disabled_file_input_opens_no_dialog() {
    let (screen, file) = mount(|| {
        let file = signal(None::<PathBuf>);
        (file, file_input(file).label("Report").disabled(true))
    });
    screen
        .script()
        .push_file_dialog(Some(PathBuf::from("new.txt")));
    let button = screen.get_by_role(Role::Button, "Report");
    assert!(button.is_disabled());
    let at = button.rect().expect("laid out").center();
    screen.click_at(at.x, at.y);
    assert_eq!(file.get_untracked(), None);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
