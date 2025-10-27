pub fn zeros() -> [u32; 100] {
    let arry: [u32; 100] = [0; 100];
    arry
}

pub fn first_3(s: &[u32]) -> &[u32] {
    let num = &s[..3];
    num
}

pub fn last_3(s: &[u32]) -> &[u32] {
    let num = &s[s.len()-3..];
    num
}
