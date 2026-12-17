use std::path::PathBuf;

use super::Environment;

fn folder_with(variables: &[(&str, &str)]) -> Option<PathBuf> {
    let environment = Environment {
        variables: variables
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect(),
    };
    environment.folder().ok().map(|folder| folder.path)
}

#[test]
fn the_folder_lies_in_the_users_home() {
    assert_eq!(
        folder_with(&[("HOME", "/h/ann")]),
        Some(PathBuf::from("/h/ann/.codemode-sandbox"))
    );
}

#[test]
fn a_variable_moves_the_folder() {
    let both = [("HOME", "/h/ann"), ("CODEMODE_SANDBOX_HOME", "/short")];

    assert_eq!(folder_with(&both), Some(PathBuf::from("/short")));
    assert_eq!(folder_with(&both[1..]), Some(PathBuf::from("/short")));
}

#[test]
fn an_empty_variable_does_not_count() {
    assert_eq!(
        folder_with(&[("HOME", "/h/ann"), ("CODEMODE_SANDBOX_HOME", "")]),
        Some(PathBuf::from("/h/ann/.codemode-sandbox"))
    );
    assert_eq!(folder_with(&[("HOME", "")]), None);
}

#[test]
fn the_variables_of_the_program_are_read() {
    assert!(Environment::read().variables.contains_key("PATH"));
}
