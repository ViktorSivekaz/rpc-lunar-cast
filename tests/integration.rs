use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("rpc_lunar_cast")
        .unwrap()
        .assert()
        .success();
}