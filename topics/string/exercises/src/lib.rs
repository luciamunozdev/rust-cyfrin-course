pub fn hello() -> String {
    let msg: String = String::from("Hello Rust");
    msg
}

pub fn greet(name: &str) -> String {
    let mut s = "Hello ".to_string();
    s += name;
    s
}

pub fn append(mut s: String) -> String {
    s+= "!";
    s
}

/* pub fn hello() -> String {
    "Hello Rust".to_string()
}

pub fn greet(name: &str) -> String {
    format!("Hello {}", name)
}

pub fn append(mut s: String) -> String {
    s += "!";
    s
}
 */