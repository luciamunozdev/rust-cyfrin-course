use std::collections::HashMap;

pub fn init(address: String, amount: u32) -> HashMap<String, u32> {
    let mut resMap: HashMap<String, u32> = HashMap::new();
    resMap.insert(address, amount);
    resMap
}
