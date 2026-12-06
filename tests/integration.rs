use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("bold_phoenix_stack")
        .unwrap()
        .assert()
        .success();
}